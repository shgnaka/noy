mod engine;
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SampleFormat, SizedSample,
};
use engine::{Color, Noise};
use std::{
    error::Error,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
const HELP:&str="noy white|pink|brown [-v 0..1] [-t 30s|20m|1h]\nnoy devices\nDefault gain 0.25. Ctrl+C stops playback on the default output.";
fn duration(s: &str) -> Result<Duration> {
    let (v, m) = match s.as_bytes().last() {
        Some(b's') => (&s[..s.len() - 1], 1),
        Some(b'm') => (&s[..s.len() - 1], 60),
        Some(b'h') => (&s[..s.len() - 1], 3600),
        _ => (s, 1),
    };
    let n = v
        .parse::<u64>()?
        .checked_mul(m)
        .filter(|n| *n > 0)
        .ok_or("invalid duration")?;
    Ok(Duration::from_secs(n))
}
struct Player {
    noise: Noise,
    rate: u64,
    phase: u64,
    a: [f32; 2],
    b: [f32; 2],
    gain: f32,
}
fn next(n: &mut Noise) -> [f32; 2] {
    let mut p = [0; 4];
    n.fill(&mut p);
    [0, 2].map(|i| i16::from_le_bytes([p[i], p[i + 1]]) as f32 / 32768.)
}
impl Player {
    fn new(mut noise: Noise, rate: u32, gain: f32) -> Self {
        Self {
            a: next(&mut noise),
            b: next(&mut noise),
            noise,
            rate: rate.into(),
            phase: 0,
            gain,
        }
    }
    fn render<T: SizedSample + FromSample<f32>>(&mut self, out: &mut [T], channels: usize) {
        for frame in out.chunks_exact_mut(channels) {
            let t = self.phase as f32 / self.rate as f32;
            let [l, r] = [0, 1].map(|i| (self.a[i] + t * (self.b[i] - self.a[i])) * self.gain);
            if channels == 1 {
                frame[0] = T::from_sample((l + r) * 0.5)
            } else {
                frame[0] = T::from_sample(l);
                frame[1] = T::from_sample(r);
                frame[2..].fill(T::EQUILIBRIUM);
            }
            self.phase += 48000;
            while self.phase >= self.rate {
                self.phase -= self.rate;
                self.a = self.b;
                self.b = next(&mut self.noise);
            }
        }
    }
}
fn buffer_frames(rate: u32, limits: &cpal::SupportedBufferSize) -> u32 {
    // One tenth of a second, rounded to the nearest whole frame.
    let frames = ((u64::from(rate) + 5) / 10).max(1) as u32;
    match *limits {
        cpal::SupportedBufferSize::Range { min, max } if max >= min && max > 0 => {
            frames.clamp(min, max)
        }
        _ => frames,
    }
}

fn stream<T: SizedSample + FromSample<f32>>(
    d: &cpal::Device,
    c: &cpal::StreamConfig,
    mut player: Player,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream> {
    let channels = c.channels as usize;
    Ok(d.build_output_stream(
        c,
        move |buf: &mut [T], _| player.render(buf, channels),
        move |e| {
            eprintln!("{e}");
            failed.store(true, Ordering::Relaxed)
        },
        None,
    )?)
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    let color = match cmd.as_str() {
        "" | "-h" | "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        "-V" | "--version" => {
            println!("noy {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "devices" if args.len() == 0 => {
            for d in cpal::default_host().output_devices()? {
                println!("{}", d.name()?)
            }
            return Ok(());
        }
        "white" => Color::White,
        "pink" => Color::Pink,
        "brown" => Color::Brown,
        _ => return Err(HELP.into()),
    };
    let mut gain = 0.25f32;
    let mut limit = None;
    while let Some(key) = args.next() {
        let val = args.next().ok_or(HELP)?;
        match key.as_str() {
            "-v" | "--volume" => gain = val.parse()?,
            "-t" | "--duration" => limit = Some(duration(&val)?),
            _ => return Err(HELP.into()),
        }
    }
    if !(0.0..=1.0).contains(&gain) {
        return Err("volume must be 0..1".into());
    }
    let d = cpal::default_host()
        .default_output_device()
        .ok_or("no default output")?;
    let fmt = d.default_output_config()?;
    let cfg = fmt.config();
    if cfg.channels == 0 || cfg.sample_rate.0 == 0 {
        return Err("invalid output configuration".into());
    }
    let seed = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as u64;
    let stop = Arc::new(AtomicBool::new(false));
    let signal = stop.clone();
    ctrlc::set_handler(move || signal.store(true, Ordering::Relaxed))?;
    let failed = Arc::new(AtomicBool::new(false));
    let open = |buffer_size| -> Result<cpal::Stream> {
        let mut config = cfg.clone();
        config.buffer_size = buffer_size;
        let player = Player::new(Noise::new(color, seed), config.sample_rate.0, gain);
        macro_rules! output {
            ($($f:ident:$t:ty),*) => {
                match fmt.sample_format() {
                    $(SampleFormat::$f => stream::<$t>(&d, &config, player, failed.clone()),)*
                    other => Err(format!("unsupported format {other:?}").into()),
                }
            };
        }
        output!(F32:f32,F64:f64,I8:i8,I16:i16,I32:i32,I64:i64,U8:u8,U16:u16,U32:u32,U64:u64)
    };
    let frames = buffer_frames(cfg.sample_rate.0, fmt.buffer_size());
    let audio = match open(cpal::BufferSize::Fixed(frames)) {
        Ok(audio) => {
            eprintln!("noy: requested {frames} buffer frames");
            audio
        }
        Err(err) => {
            eprintln!("noy: {frames} frames failed ({err}); retrying with default buffer");
            open(cpal::BufferSize::Default)?
        }
    };
    audio.play()?;
    let start = Instant::now();
    eprintln!(
        "noy {cmd} | {} Hz | gain {gain} | Ctrl+C to stop",
        cfg.sample_rate.0
    );
    while !stop.load(Ordering::Relaxed) && limit.is_none_or(|t| start.elapsed() < t) {
        if failed.load(Ordering::Relaxed) {
            return Err("output failed".into());
        }
        std::thread::sleep(Duration::from_millis(10))
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buffer_targets_100_ms_within_device_limits() {
        use cpal::SupportedBufferSize::{Range, Unknown};
        assert_eq!(buffer_frames(44100, &Unknown), 4410);
        assert_eq!(buffer_frames(48000, &Unknown), 4800);
        assert_eq!(buffer_frames(96000, &Unknown), 9600);
        let limits = Range { min: 1024, max: 4096 };
        assert_eq!(buffer_frames(48000, &limits), 4096);
        assert_eq!(buffer_frames(8000, &limits), 1024);
        assert_eq!(buffer_frames(32000, &limits), 3200);
    }

    #[test]
    fn time() {
        assert_eq!(duration("2m").unwrap().as_secs(), 120);
        for s in ["0", "-4", "5x", "18446744073709551615h"] {
            assert!(duration(s).is_err())
        }
    }
    #[test]
    fn original_pcm() {
        let mut pcm = [0; 3840];
        Noise::new(Color::Pink, 42).fill(&mut pcm);
        let mut p = Player::new(Noise::new(Color::Pink, 42), 48000, 1.);
        let mut out = [0i16; 1920];
        for b in out.chunks_mut(96) {
            p.render(b, 2)
        }
        assert!(out.iter().flat_map(|s| s.to_le_bytes()).eq(pcm));
    }
    #[test]
    fn rates() {
        for rate in [44100, 96000] {
            let mut p = Player::new(Noise::new(Color::Brown, 1), rate, 0.5);
            let mut buf = vec![0f32; rate as usize];
            p.render(&mut buf, 1);
            assert_eq!(p.phase, 0);
            assert!(buf.iter().any(|s| *s != 0.));
            assert!(buf.iter().all(|s| s.abs() <= 0.45));
        }
    }
}
