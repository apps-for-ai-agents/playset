use crate::mixer::Mixer;
use crate::ring::{ring, Consumer, Producer};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SizedSample};
use playset_scene::AudioCmd;

pub struct AudioOut {
    _stream: cpal::Stream,
    tx: Producer<AudioCmd>,
    pub sample_rate: u32,
    pub channels: u16,
    pub dropped: u64,
}

impl AudioOut {
    pub fn open() -> Result<AudioOut, String> {
        AudioOut::open_seeded(0x9A7_5E7)
    }

    pub fn open_seeded(seed: u64) -> Result<AudioOut, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or_else(|| "no audio output device".to_string())?;
        let sup = device.default_output_config().map_err(|e| e.to_string())?;
        let fmt = sup.sample_format();
        let config: cpal::StreamConfig = sup.into();
        let sample_rate = config.sample_rate;
        let channels = config.channels;
        let (tx, rx) = ring::<AudioCmd>(2048);
        let mut mixer = Mixer::new(sample_rate);
        mixer.set_seed(seed);
        let stream = match fmt {
            cpal::SampleFormat::F32 => build::<f32>(&device, config, mixer, rx),
            cpal::SampleFormat::I16 => build::<i16>(&device, config, mixer, rx),
            cpal::SampleFormat::I32 => build::<i32>(&device, config, mixer, rx),
            cpal::SampleFormat::U16 => build::<u16>(&device, config, mixer, rx),
            cpal::SampleFormat::F64 => build::<f64>(&device, config, mixer, rx),
            other => Err(format!("unsupported sample format {other}")),
        }?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(AudioOut { _stream: stream, tx, sample_rate, channels, dropped: 0 })
    }

    pub fn send(&mut self, cmd: AudioCmd) -> bool {
        match self.tx.push(cmd) {
            Ok(()) => true,
            Err(_) => {
                self.dropped += 1;
                false
            }
        }
    }

    pub fn send_all(&mut self, cmds: impl IntoIterator<Item = AudioCmd>) {
        for c in cmds {
            self.send(c);
        }
    }
}

fn build<T>(device: &cpal::Device, config: cpal::StreamConfig, mut mixer: Mixer, mut rx: Consumer<AudioCmd>) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let ch = (config.channels as usize).max(1);
    let mut scratch = vec![0f32; 4096];
    let err = |e: cpal::Error| eprintln!("playset audio: {e}");
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                while let Some(c) = rx.pop() {
                    mixer.handle(&c);
                }
                let frames = data.len() / ch;
                let mut done = 0;
                while done < frames {
                    let n = (frames - done).min(scratch.len() / 2);
                    let buf = &mut scratch[..n * 2];
                    mixer.render(buf);
                    for i in 0..n {
                        let base = (done + i) * ch;
                        if ch == 1 {
                            data[base] = T::from_sample((buf[i * 2] + buf[i * 2 + 1]) * 0.5);
                        } else {
                            data[base] = T::from_sample(buf[i * 2]);
                            data[base + 1] = T::from_sample(buf[i * 2 + 1]);
                            for k in 2..ch {
                                data[base + k] = T::from_sample(0.0f32);
                            }
                        }
                    }
                    done += n;
                }
            },
            err,
            None,
        )
        .map_err(|e| e.to_string())
}
