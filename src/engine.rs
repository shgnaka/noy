const SAMPLE_RATE: f32 = 48_000.0;
const FRAME_BYTES: usize = 4;
const FADE_FRAMES: usize = 2_400;
const PINK_ROWS: usize = 12;

#[derive(Clone, Copy)]
pub enum Color {
    White = 0,
    Pink = 1,
    Brown = 2,
}

struct Channel {
    rng: u64,
    pink_rows: [f32; PINK_ROWS],
    pink_sum: f32,
    pink_index: u32,
    brown: f32,
    leak: f32,
    brown_gain: f32,
}

impl Channel {
    fn new(seed: u64, color: Color) -> Self {
        let leak = (-std::f32::consts::TAU * 10.0 / SAMPLE_RATE).exp();
        let mut channel = Self {
            rng: seed.max(1),
            pink_rows: [0.0; PINK_ROWS],
            pink_sum: 0.0,
            pink_index: 0,
            brown: 0.0,
            leak,
            brown_gain: 0.22 * (1.0 - leak * leak).sqrt(),
        };
        if let Color::Pink = color {
            for i in 0..PINK_ROWS {
                let sample = channel.white();
                channel.pink_rows[i] = sample;
                channel.pink_sum += sample;
            }
        }
        channel
    }

    fn white(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        (self.rng >> 40) as f32 * (1.0 / 8_388_608.0) - 1.0
    }

    fn next(&mut self, color: Color) -> f32 {
        match color {
            Color::White => self.white() * 0.22,
            Color::Pink => {
                self.pink_index = self.pink_index.wrapping_add(1);
                let row = self.pink_index.trailing_zeros() as usize;
                if row < PINK_ROWS {
                    let sample = self.white();
                    self.pink_sum += sample - self.pink_rows[row];
                    self.pink_rows[row] = sample;
                }
                (self.pink_sum + self.white()) * 0.062
            }
            Color::Brown => {
                self.brown = self.leak * self.brown + self.brown_gain * self.white();
                self.brown
            }
        }
    }
}

pub struct Noise {
    color: Color,
    channels: [Channel; 2],
    fade: usize,
}

impl Noise {
    pub fn new(color: Color, seed: u64) -> Self {
        Self {
            color,
            channels: [
                Channel::new(seed | 1, color),
                Channel::new((seed ^ 0x9E3779B97F4A7C15) | 1, color),
            ],
            fade: 0,
        }
    }

    pub fn fill(&mut self, output: &mut [u8]) {
        for frame in output.chunks_exact_mut(FRAME_BYTES) {
            let gain = self.fade as f32 / FADE_FRAMES as f32;
            self.fade = (self.fade + 1).min(FADE_FRAMES);
            for (slot, channel) in frame.chunks_exact_mut(2).zip(&mut self.channels) {
                let sample = (gain * channel.next(self.color)).clamp(-0.9, 0.9);
                slot.copy_from_slice(&((sample * f32::from(i16::MAX)) as i16).to_le_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_boundaries_do_not_reset_the_generator() {
        for color in [Color::White, Color::Pink, Color::Brown] {
            let mut reference = [0; 3_888 * FRAME_BYTES];
            Noise::new(color, 42).fill(&mut reference);
            let mut output = [0; 3_888 * FRAME_BYTES];
            let mut generator = Noise::new(color, 42);
            for chunk in output.chunks_mut(444 * FRAME_BYTES) {
                generator.fill(chunk);
            }
            assert_eq!(output, reference);
        }
    }

    #[test]
    fn colors_have_distinct_correlation_and_bounded_levels() {
        for (color, expected_difference) in [
            (Color::White, 1.8..2.2),
            (Color::Pink, 0.15..0.55),
            (Color::Brown, 0.001..0.01),
        ] {
            let mut generator = Noise::new(color, 91);
            let mut chunk = [0; 960 * FRAME_BYTES];
            let mut previous = 0.0;
            let mut energy = 0.0;
            let mut differences = 0.0;
            let mut stereo_product = 0.0;
            for _ in 0..400 {
                generator.fill(&mut chunk);
                for frame in chunk.chunks_exact(FRAME_BYTES) {
                    let left = f64::from(i16::from_le_bytes([frame[0], frame[1]])) / 32768.0;
                    let right = f64::from(i16::from_le_bytes([frame[2], frame[3]])) / 32768.0;
                    let delta = left - previous;
                    assert!(left.abs() <= 0.9 && right.abs() <= 0.9);
                    energy += left * left;
                    differences += delta * delta;
                    stereo_product += left * right;
                    previous = left;
                }
            }
            assert!(expected_difference.contains(&(differences / energy)));
            assert!((stereo_product / energy).abs() < 0.12);
            assert!((0.07..0.18).contains(&(energy / (400.0 * 960.0)).sqrt()));
        }
    }
}
