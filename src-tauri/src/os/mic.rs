//! Records the default microphone as 16-bit mono PCM (little endian), the format HA's Assist takes.
//! Windows: WASAPI through cpal (already there for playback). Linux: `parecord` or `arecord`, so the .deb needs no audio
//! library.

use super::OsError;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// The microphone never stays open longer, whatever happens to the rest.
const MAX_RECORDING: Duration = Duration::from_secs(30);
/// Holds a whole recording in the 10 ms pieces of Windows, so nothing is lost while the connection opens.
const QUEUE: usize = 3000;

pub struct Recording {
    pub sample_rate: u32,
    /// Ends when the recording stops. Dropping it stops the recording.
    pub audio: mpsc::Receiver<Vec<u8>>,
    stop: Stop,
}

/// Ends a recording from elsewhere; what was said until then is kept.
#[derive(Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    pub fn stop(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Blocks until the recording has to end.
    fn wait(&self, tx: &mpsc::Sender<Vec<u8>>, mut ended: impl FnMut() -> bool) {
        let started = Instant::now();
        while !self.0.load(Ordering::SeqCst)
            && !tx.is_closed()
            && !ended()
            && started.elapsed() < MAX_RECORDING
        {
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}

impl Recording {
    pub fn stopper(&self) -> Stop {
        self.stop.clone()
    }
}

/// Mixes interleaved channels to one and averages `factor` samples into one.
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
struct Mixer {
    group: usize,
    sum: f32,
    count: usize,
}

#[cfg_attr(not(any(windows, test)), allow(dead_code))]
impl Mixer {
    /// Returns the mixer and the rate it delivers: 16 kHz if that divides `rate`, else HA converts it.
    fn new(channels: u16, rate: u32) -> (Self, u32) {
        let factor = if rate.is_multiple_of(16_000) {
            rate / 16_000
        } else {
            1
        };
        let mixer = Self {
            group: usize::from(channels.max(1)) * factor as usize,
            sum: 0.0,
            count: 0,
        };
        (mixer, rate / factor)
    }

    /// Samples from -1 to 1. An incomplete group waits for the next call.
    fn push(&mut self, samples: impl Iterator<Item = f32>) -> Vec<u8> {
        let mut out = Vec::new();
        for s in samples {
            self.sum += s;
            self.count += 1;
            if self.count == self.group {
                let mean = (self.sum / self.group as f32).clamp(-1.0, 1.0);
                out.extend(((mean * 32767.0) as i16).to_le_bytes());
                (self.sum, self.count) = (0.0, 0);
            }
        }
        out
    }
}

#[cfg(windows)]
pub fn record() -> Result<Recording, OsError> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{FromSample, SampleFormat, SizedSample};

    fn open<T>(
        device: &cpal::Device,
        config: cpal::StreamConfig,
        mut mixer: Mixer,
        tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<cpal::Stream, cpal::Error>
    where
        T: SizedSample,
        f32: FromSample<T>,
    {
        device.build_input_stream(
            config,
            move |data: &[T], _: &cpal::InputCallbackInfo| {
                let pcm = mixer.push(data.iter().map(|s| f32::from_sample_(*s)));
                if !pcm.is_empty() {
                    let _ = tx.try_send(pcm);
                }
            },
            |e| log::warn!("microphone: {e}"),
            None,
        )
    }

    fn start(tx: &mpsc::Sender<Vec<u8>>) -> Result<(cpal::Stream, u32), String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("no microphone found")?;
        let supported = device.default_input_config().map_err(|e| e.to_string())?;
        let config = supported.config();
        let (mixer, rate) = Mixer::new(config.channels, config.sample_rate);
        let tx = tx.clone();
        let stream = match supported.sample_format() {
            SampleFormat::F32 => open::<f32>(&device, config, mixer, tx),
            SampleFormat::I16 => open::<i16>(&device, config, mixer, tx),
            SampleFormat::I32 => open::<i32>(&device, config, mixer, tx),
            other => return Err(format!("unsupported sample format {other}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, rate))
    }

    let (tx, audio) = mpsc::channel(QUEUE);
    let stop = Stop::default();
    let stopped = stop.clone();
    let (ready_tx, ready) = std::sync::mpsc::channel();
    // The stream is bound to its thread, so the thread keeps it until the end.
    std::thread::spawn(move || match start(&tx) {
        Ok((stream, rate)) => {
            let _ = ready_tx.send(Ok(rate));
            stopped.wait(&tx, || false);
            drop(stream);
        }
        Err(e) => {
            let _ = ready_tx.send(Err(e));
        }
    });
    let sample_rate = ready
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| OsError::Command("the microphone does not answer".into()))?
        .map_err(|e| OsError::Command(format!("microphone: {e}")))?;
    Ok(Recording {
        sample_rate,
        audio,
        stop,
    })
}

#[cfg(target_os = "linux")]
pub fn record() -> Result<Recording, OsError> {
    use std::io::Read;
    use std::process::{Command, Stdio};

    const RECORDERS: [(&str, &[&str]); 2] = [
        (
            "parecord",
            &[
                "--raw",
                "--format=s16le",
                "--rate=16000",
                "--channels=1",
                "--latency-msec=50",
            ],
        ),
        (
            "arecord",
            &["-q", "-t", "raw", "-f", "S16_LE", "-r", "16000", "-c", "1"],
        ),
    ];
    let mut child = RECORDERS
        .iter()
        .find_map(|(program, args)| {
            Command::new(program)
                .args(*args)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()
        })
        .ok_or_else(|| {
            OsError::Command("no recorder found (parecord from pulseaudio-utils or arecord)".into())
        })?;
    let mut out = child.stdout.take().expect("stdout is piped");
    let (tx, audio) = mpsc::channel(QUEUE);
    let stop = Stop::default();
    let (stopped, watched) = (stop.clone(), tx.clone());
    std::thread::spawn(move || {
        stopped.wait(&watched, || !matches!(child.try_wait(), Ok(None)));
        let _ = child.kill();
        let _ = child.wait();
    });
    std::thread::spawn(move || {
        let mut buf = [0; 3200];
        let mut half = Vec::new(); // a pipe can cut a sample in two
        while let Ok(n @ 1..) = out.read(&mut buf) {
            half.extend_from_slice(&buf[..n]);
            let rest = half.split_off(half.len() & !1);
            if tx
                .blocking_send(std::mem::replace(&mut half, rest))
                .is_err()
            {
                break;
            }
        }
    });
    Ok(Recording {
        sample_rate: 16_000,
        audio,
        stop,
    })
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn record() -> Result<Recording, OsError> {
    Err(OsError::Unsupported("microphone"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixes_stereo_48k_to_mono_16k_across_calls() {
        let (mut m, rate) = Mixer::new(2, 48_000);
        assert_eq!(rate, 16_000);
        // 6 samples (3 frames of 2 channels) make one output sample.
        assert!(m.push([1.0, 0.0, 1.0, 0.0].into_iter()).is_empty());
        let out = m.push([1.0, 0.0, -9.0, -9.0].into_iter());
        assert_eq!(out, ((0.5 * 32767.0) as i16).to_le_bytes());
        let out = m.push([-9.0; 4].into_iter());
        assert_eq!(out, (-32767i16).to_le_bytes(), "clipped, not wrapped");
    }

    #[test]
    fn keeps_a_rate_that_16k_does_not_divide() {
        let (mut m, rate) = Mixer::new(1, 44_100);
        assert_eq!(rate, 44_100);
        assert_eq!(m.push([0.0, 0.0].into_iter()).len(), 4);
    }

    /// Needs a sound server with an input.
    #[tokio::test]
    #[ignore]
    async fn records_until_stopped() {
        let mut rec = record().unwrap();
        let stop = rec.stopper();
        let mut bytes = 0;
        while bytes < 32_000 {
            let next = tokio::time::timeout(Duration::from_secs(5), rec.audio.recv()).await;
            bytes += next.expect("audio arrives").expect("still recording").len();
        }
        stop.stop();
        let rest = async { while rec.audio.recv().await.is_some() {} };
        tokio::time::timeout(Duration::from_secs(2), rest)
            .await
            .expect("ends after stop");
    }
}
