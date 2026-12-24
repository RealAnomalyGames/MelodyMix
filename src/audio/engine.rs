
use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Stream, StreamConfig};
use crossbeam_channel::{unbounded, Receiver, Sender};

#[derive(Debug)]
pub struct AudioSample {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

struct Voice {
    sample: Arc<AudioSample>,
    position: f64,
    step: f64,
}

enum AudioCommand {
    Play {
        sample: Arc<AudioSample>,
        pitch_ratio: f64,
    },
}

pub struct AudioEngine {
    sender: Sender<AudioCommand>,
    receiver: Receiver<AudioCommand>,

    stream: Option<Stream>,
    devices: Vec<String>,
    selected_device: Option<String>,

    output_sample_rate: u32,

    pub test_sample_path: String,
    pub test_sample: Option<Arc<AudioSample>>,
    pub status: String,
}

impl AudioEngine {
    pub fn new() -> Self {
        let (sender, receiver) = unbounded();

        let mut engine = Self {
            sender,
            receiver,
            stream: None,
            devices: Vec::new(),
            selected_device: None,
            output_sample_rate: 44100,
            test_sample_path: String::new(),
            test_sample: None,
            status: "Initializing audio...".to_string(),
        };

        engine.refresh_devices();

        let default_device = cpal::default_host()
            .default_output_device();

        if let Some(device) = default_device {
            match device.name() {
                Ok(name) => {
                    if let Err(error) = engine.select_output_device(&name) {
                        engine.status = error;
                    }
                }
                Err(error) => {
                    engine.status = error.to_string();
                }
            }
        } else {
            engine.status = "No audio output device found.".to_string();
        }

        engine
    }

    pub fn refresh_devices(&mut self) {
        self.devices.clear();

        if let Ok(devices) = cpal::default_host().output_devices() {
            for device in devices {
                if let Ok(name) = device.name() {
                    self.devices.push(name);
                }
            }
        }
    }

    pub fn device_names(&self) -> &[String] {
        &self.devices
    }

    pub fn selected_device(&self) -> Option<&str> {
        self.selected_device.as_deref()
    }

    pub fn output_sample_rate(&self) -> u32 {
        self.output_sample_rate
    }

    pub fn select_output_device(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        let host = cpal::default_host();

        let devices = host
            .output_devices()
            .map_err(|e| e.to_string())?;

        let device = devices
            .into_iter()
            .find(|device| {
                device.name().map(|n| n == name).unwrap_or(false)
            })
            .ok_or_else(|| "Audio device not found.".to_string())?;

        let supported = device
            .default_output_config()
            .map_err(|e| e.to_string())?;

        if supported.sample_format() != cpal::SampleFormat::F32 {
            return Err(
                "This audio device does not provide an F32 output format."
                    .to_string()
            );
        }

        let config: StreamConfig = supported.into();
        let sample_rate = config.sample_rate.0;
        let channels = config.channels as usize;

        let receiver = self.receiver.clone();

        let mut voices: Vec<Voice> = Vec::with_capacity(128);

        let stream = device
            .build_output_stream(
                &config,

                move |output: &mut [f32], _| {
                    while let Ok(command) = receiver.try_recv() {
                        match command {
                            AudioCommand::Play {
                                sample,
                                pitch_ratio,
                            } => {
                                if voices.len() < 128 {
                                    let step =
                                        (sample.sample_rate as f64
                                            / sample_rate as f64)
                                            * pitch_ratio;

                                    voices.push(Voice {
                                        sample,
                                        position: 0.0,
                                        step,
                                    });
                                }
                            }
                        }
                    }

                    for frame in output.chunks_mut(channels) {
                        let mut mixed = 0.0_f32;

                        for voice in &mut voices {
                            let index = voice.position as usize;

                            if index >= voice.sample.samples.len() {
                                continue;
                            }

                            let next = (index + 1)
                                .min(voice.sample.samples.len() - 1);

                            let fraction =
                                (voice.position - index as f64) as f32;

                            let first = voice.sample.samples[index];
                            let second = voice.sample.samples[next];

                            let value =
                                first + (second - first) * fraction;

                            mixed += value;
                            voice.position += voice.step;
                        }

                        let output_value = mixed.clamp(-1.0, 1.0);

                        for channel in frame {
                            *channel = output_value;
                        }
                    }

                    voices.retain(|voice| {
                        voice.position
                            < voice.sample.samples.len() as f64
                    });
                },

                |error| {
                    eprintln!("Audio output error: {error}");
                },

                None,
            )
            .map_err(|e| e.to_string())?;

        stream.play().map_err(|e| e.to_string())?;

        self.output_sample_rate = sample_rate;
        self.selected_device = Some(name.to_string());
        self.stream = Some(stream);
        self.status = format!("Audio ready: {name}");

        Ok(())
    }

    pub fn load_wav(
        path: &str,
    ) -> Result<Arc<AudioSample>, String> {
        let mut reader = hound::WavReader::open(path)
            .map_err(|e| e.to_string())?;

        let spec = reader.spec();
        let channels = spec.channels as usize;

        if channels == 0 {
            return Err("Invalid WAV channel count.".to_string());
        }

        let raw_samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => {
                reader
                    .samples::<f32>()
                    .map(|sample| {
                        sample.map_err(|e| e.to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?
            }

            hound::SampleFormat::Int => {
                let divisor =
                    2_f32.powi(spec.bits_per_sample as i32 - 1);

                reader
                    .samples::<i32>()
                    .map(|sample| {
                        sample
                            .map(|value| value as f32 / divisor)
                            .map_err(|e| e.to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?
            }
        };

        let mut mono = Vec::with_capacity(
            raw_samples.len() / channels
        );

        for frame in raw_samples.chunks(channels) {
            let average = frame.iter().sum::<f32>()
                / frame.len() as f32;

            mono.push(average.clamp(-1.0, 1.0));
        }

        if mono.is_empty() {
            return Err("The WAV file contains no audio.".to_string());
        }

        Ok(Arc::new(AudioSample {
            samples: mono,
            sample_rate: spec.sample_rate,
        }))
    }

    pub fn play_melodic(
        &self,
        sample: Arc<AudioSample>,
        note: u8,
        root_note: u8,
    ) {
        let semitones = note as f64 - root_note as f64;

        let pitch_ratio = 2.0_f64.powf(semitones / 12.0);

        let _ = self.sender.send(AudioCommand::Play {
            sample,
            pitch_ratio,
        });
    }

    pub fn play_one_shot(
        &self,
        sample: Arc<AudioSample>,
    ) {
        let _ = self.sender.send(AudioCommand::Play {
            sample,
            pitch_ratio: 1.0,
        });
    }

    pub fn load_test_sample(&mut self) {
        match Self::load_wav(&self.test_sample_path) {
            Ok(sample) => {
                self.test_sample = Some(sample);
                self.status = "WAV loaded successfully.".to_string();
            }

            Err(error) => {
                self.status = format!("WAV loading failed: {error}");
            }
        }
    }

    pub fn play_test_melodic(&self, note: u8) {
        if let Some(sample) = &self.test_sample {
            self.play_melodic(
                Arc::clone(sample),
                note,
                60,
            );
        }
    }

    pub fn play_test_one_shot(&self) {
        if let Some(sample) = &self.test_sample {
            self.play_one_shot(Arc::clone(sample));
        }
    }
}
