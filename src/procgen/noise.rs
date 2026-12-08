use glam::Vec3;

/// Small seeded random number generator using SplitMix64
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed)
    }

    /// Seed for any word, from the FNV-1a hash of its trimmed lowercase
    /// text. Written by hand so seeds stay the same across Rust versions
    pub fn seed_from_text(text: &str) -> u64 {
        text.trim()
            .to_lowercase()
            .bytes()
            .fold(0xCBF2_9CE4_8422_2325, |h, b| {
                (h ^ b as u64).wrapping_mul(0x0100_0000_01B3)
            })
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1)
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform in [lo, hi)
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }

    /// A whole number from 0 up to but not including `n`
    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// A whole number from `lo` to `hi` inclusive
    pub fn int(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.below((hi - lo + 1) as usize) as u32
    }

    /// A random element of `list`
    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[self.below(list.len())]
    }

    /// One of the `k` items in `list` with the largest `dist`
    pub fn pick_far<T: Copy>(&mut self, list: &[T], k: usize, dist: impl Fn(T) -> f32) -> T {
        let mut sorted = list.to_vec();
        sorted.sort_by(|&a, &b| dist(b).total_cmp(&dist(a)));
        sorted[self.below(k)]
    }
}

/// Hashes a lattice corner and a seed into 32 random bits
fn hash(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed
        ^ (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ (z as u32).wrapping_mul(0xCB1A_B31F);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

/// The 12 edge directions of a cube, as in improved Perlin noise
const GRADIENTS: [Vec3; 12] = [
    Vec3::new(1.0, 1.0, 0.0),
    Vec3::new(-1.0, 1.0, 0.0),
    Vec3::new(1.0, -1.0, 0.0),
    Vec3::new(-1.0, -1.0, 0.0),
    Vec3::new(1.0, 0.0, 1.0),
    Vec3::new(-1.0, 0.0, 1.0),
    Vec3::new(1.0, 0.0, -1.0),
    Vec3::new(-1.0, 0.0, -1.0),
    Vec3::new(0.0, 1.0, 1.0),
    Vec3::new(0.0, -1.0, 1.0),
    Vec3::new(0.0, 1.0, -1.0),
    Vec3::new(0.0, -1.0, -1.0),
];

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// 3D gradient noise, roughly in [-1, 1]
fn perlin(p: Vec3, seed: u32) -> f32 {
    let cell = p.floor();
    let f = p - cell;
    let (x, y, z) = (cell.x as i32, cell.y as i32, cell.z as i32);

    // Dot product of the corner gradient with the offset to that corner
    let corner = |dx: i32, dy: i32, dz: i32| {
        let g = GRADIENTS[(hash(x + dx, y + dy, z + dz, seed) % 12) as usize];
        g.dot(f - Vec3::new(dx as f32, dy as f32, dz as f32))
    };

    let (u, v, w) = (fade(f.x), fade(f.y), fade(f.z));
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x00 = lerp(corner(0, 0, 0), corner(1, 0, 0), u);
    let x10 = lerp(corner(0, 1, 0), corner(1, 1, 0), u);
    let x01 = lerp(corner(0, 0, 1), corner(1, 0, 1), u);
    let x11 = lerp(corner(0, 1, 1), corner(1, 1, 1), u);
    lerp(lerp(x00, x10, v), lerp(x01, x11, v), w)
}

/// Fractal sum of octaves, each at twice the frequency and half the
/// amplitude. Roughly in [-1, 1]
pub fn fbm(p: Vec3, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for i in 0..octaves {
        sum += amp * perlin(p * freq, seed.wrapping_add(i));
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_zero_on_lattice_and_deterministic() {
        assert_eq!(perlin(Vec3::new(3.0, -2.0, 5.0), 7), 0.0);
        let p = Vec3::new(0.3, 1.7, -2.2);
        assert_eq!(fbm(p, 4, 1), fbm(p, 4, 1));
        assert_ne!(fbm(p, 4, 1), fbm(p, 4, 2));
    }

    #[test]
    fn rng_stays_in_range() {
        let mut rng = Rng::new(42);
        for _ in 0..1000 {
            let x = rng.range(2.0, 3.0);
            assert!((2.0..3.0).contains(&x));
        }
    }
}
