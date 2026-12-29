// GERADO por tools/importa_horizon.py. Não editar.
// Horizon, commit ec103f73863e7c82b0de8d8499a990bf75b0d7a1, LGPL-3.0-or-later.
#![allow(dead_code)]
#[allow(unused_imports)]
use crate::mat::Mat;
use crate::mundo::BlockPos;

// --- crates/horizon-core/src/random.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidBound;

pub trait RandomSource: Sized {
    type Positional: PositionalRandom<Source = Self>;
    fn set_seed(&mut self, seed: i64);
    fn next_int(&mut self) -> i32;
    fn next_int_bound(&mut self, bound: i32) -> Result<i32, InvalidBound>;
    fn next_long(&mut self) -> i64;
    fn next_boolean(&mut self) -> bool;
    fn next_float(&mut self) -> f32;
    fn next_double(&mut self) -> f64;
    /// MarsagliaPolarGaussian over this source; the cached second value is
    /// part of the source state (reset by `set_seed` where vanilla resets it).
    fn next_gaussian(&mut self) -> f64;
    fn fork_positional(&mut self) -> Self::Positional;
    fn fork(&mut self) -> Self
    where
        Self: Sized;

    fn consume_count(&mut self, count: i32) {
        for _ in 0..count {
            self.next_int();
        }
    }
    fn next_int_between_inclusive(&mut self, min: i32, max: i32) -> Result<i32, InvalidBound> {
        self.next_int_bound(max.wrapping_sub(min).wrapping_add(1))
            .map(|v| v.wrapping_add(min))
    }
    fn next_int_between(&mut self, origin: i32, bound: i32) -> Result<i32, InvalidBound> {
        if origin >= bound {
            return Err(InvalidBound);
        }
        self.next_int_bound(bound.wrapping_sub(origin))
            .map(|v| v.wrapping_add(origin))
    }
    fn triangle(&mut self, mean: f64, deviation: f64) -> f64 {
        mean + deviation * (self.next_double() - self.next_double())
    }
    fn triangle_float(&mut self, mean: f32, deviation: f32) -> f32 {
        mean + deviation * (self.next_float() - self.next_float())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct XoroshiroRandom {
    lo: u64,
    hi: u64,
    gaussian: Option<f64>,
}

impl XoroshiroRandom {
    const GOLDEN_RATIO: u64 = 0x9e37_79b9_7f4a_7c15;
    const SILVER_RATIO: u64 = 0x6a09_e667_f3bc_c909;

    pub fn new(seed: i64) -> Self {
        let lo = seed as u64 ^ Self::SILVER_RATIO;
        Self::from_state(
            mix_stafford13(lo),
            mix_stafford13(lo.wrapping_add(Self::GOLDEN_RATIO)),
        )
    }

    /// The generator's two state words (`Xoroshiro128PlusPlus.CODEC`).
    pub fn state_words(&self) -> (u64, u64) {
        (self.lo, self.hi)
    }

    pub fn from_state(lo: u64, hi: u64) -> Self {
        if lo | hi == 0 {
            Self {
                lo: Self::GOLDEN_RATIO,
                hi: Self::SILVER_RATIO,
                gaussian: None,
            }
        } else {
            Self {
                lo,
                hi,
                gaussian: None,
            }
        }
    }
}

impl RandomSource for XoroshiroRandom {
    type Positional = XoroshiroPositionalRandom;
    fn fork_positional(&mut self) -> Self::Positional {
        let lo = self.next_long() as u64;
        let hi = self.next_long() as u64;
        XoroshiroPositionalRandom::new(lo, hi)
    }
    fn set_seed(&mut self, seed: i64) {
        *self = Self::new(seed);
    }
    fn next_int(&mut self) -> i32 {
        self.next_long() as i32
    }

    fn next_int_bound(&mut self, bound: i32) -> Result<i32, InvalidBound> {
        if bound <= 0 {
            return Err(InvalidBound);
        }
        let bound = bound as u32;
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let product = u64::from(self.next_int() as u32) * u64::from(bound);
            if product as u32 >= threshold {
                return Ok((product >> 32) as i32);
            }
        }
    }

    fn next_long(&mut self) -> i64 {
        let lo = self.lo;
        let hi = self.hi ^ lo;
        let result = lo.wrapping_add(self.hi).rotate_left(17).wrapping_add(lo);
        self.lo = lo.rotate_left(49) ^ hi ^ (hi << 21);
        self.hi = hi.rotate_left(28);
        result as i64
    }

    fn next_boolean(&mut self) -> bool {
        self.next_long() & 1 != 0
    }
    fn next_float(&mut self) -> f32 {
        ((self.next_long() as u64) >> 40) as f32 * (1.0 / 16_777_216.0)
    }
    fn next_double(&mut self) -> f64 {
        ((self.next_long() as u64) >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }
    fn next_gaussian(&mut self) -> f64 {
        let mut cache = self.gaussian.take();
        let value = marsaglia_polar(&mut cache, || self.next_double());
        self.gaussian = cache;
        value
    }
    fn fork(&mut self) -> Self {
        let lo = self.next_long() as u64;
        let hi = self.next_long() as u64;
        Self::from_state(lo, hi)
    }
}

/// MarsagliaPolarGaussian.nextGaussian with an external second-value cache.
pub fn marsaglia_polar(cache: &mut Option<f64>, mut next_double: impl FnMut() -> f64) -> f64 {
    if let Some(value) = cache.take() {
        return value;
    }
    loop {
        let x = 2.0 * next_double() - 1.0;
        let y = 2.0 * next_double() - 1.0;
        let radius = x * x + y * y;
        if radius >= 1.0 || radius == 0.0 {
            continue;
        }
        let multiplier = (-2.0 * libm::log(radius) / radius).sqrt();
        *cache = Some(y * multiplier);
        return x * multiplier;
    }
}

pub const fn mix_stafford13(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

// --- crates/horizon-core/src/random/positional.rs
#[allow(clippy::wrong_self_convention)] // These are seeded factories, matching Java's fromSeed/fromHashOf.
pub trait PositionalRandom {
    type Source: RandomSource;
    fn at(&self, position: BlockPos) -> Self::Source;
    fn from_seed(&self, seed: i64) -> Self::Source;
    fn from_hash_of(&self, name: &str) -> Self::Source;
    fn from_hash_of_utf16(&self, name: &[u16]) -> Self::Source;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XoroshiroPositionalRandom {
    lo: u64,
    hi: u64,
}

impl XoroshiroPositionalRandom {
    pub const fn new(lo: u64, hi: u64) -> Self {
        Self { lo, hi }
    }
}

impl PositionalRandom for XoroshiroPositionalRandom {
    type Source = XoroshiroRandom;
    fn at(&self, position: BlockPos) -> Self::Source {
        XoroshiroRandom::from_state(position_seed(position) as u64 ^ self.lo, self.hi)
    }
    fn from_seed(&self, seed: i64) -> Self::Source {
        XoroshiroRandom::from_state(seed as u64 ^ self.lo, seed as u64 ^ self.hi)
    }
    fn from_hash_of(&self, name: &str) -> Self::Source {
        let [lo, hi] = seed_from_hash(name);
        XoroshiroRandom::from_state(lo ^ self.lo, hi ^ self.hi)
    }
    fn from_hash_of_utf16(&self, name: &[u16]) -> Self::Source {
        let [lo, hi] = seed_from_hash_utf16(name);
        XoroshiroRandom::from_state(lo ^ self.lo, hi ^ self.hi)
    }
}

/// Mth.getSeed's signed Java arithmetic, including the initial int product.
pub const fn position_seed(position: BlockPos) -> i64 {
    let mixed = position.x.wrapping_mul(3_129_871) as i64
        ^ (position.z as i64).wrapping_mul(116_129_781)
        ^ position.y as i64;
    mixed
        .wrapping_mul(mixed)
        .wrapping_mul(42_317_861)
        .wrapping_add(mixed.wrapping_mul(11))
        >> 16
}

// --- crates/horizon-core/src/random/hash.rs
const K: [u32; 64] = [
    0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
    0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
    0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
    0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
    0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
    0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
    0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
    0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
];

const SHIFT: [[u32; 4]; 4] = [
    [7, 12, 17, 22],
    [5, 9, 14, 20],
    [4, 11, 16, 23],
    [6, 10, 15, 21],
];

struct Md5 {
    state: [u32; 4],
    buffer: [u8; 64],
    used: usize,
    bytes: u64,
}

impl Md5 {
    fn new() -> Self {
        Self {
            state: [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476],
            buffer: [0; 64],
            used: 0,
            bytes: 0,
        }
    }
    fn block(&mut self, block: &[u8; 64]) {
        let words = core::array::from_fn::<_, 16, _>(|i| {
            u32::from_le_bytes(block[i * 4..i * 4 + 4].try_into().unwrap())
        });
        let [mut a, mut b, mut c, mut d] = self.state;
        for (i, constant) in K.iter().enumerate() {
            let (mix, index) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let next = b.wrapping_add(
                a.wrapping_add(mix)
                    .wrapping_add(*constant)
                    .wrapping_add(words[index])
                    .rotate_left(SHIFT[i / 16][i % 4]),
            );
            a = d;
            d = c;
            c = b;
            b = next;
        }
        for (old, value) in self.state.iter_mut().zip([a, b, c, d]) {
            *old = old.wrapping_add(value);
        }
    }
    fn update(&mut self, mut input: &[u8]) {
        self.bytes = self.bytes.wrapping_add(input.len() as u64);
        if self.used != 0 {
            let count = (64 - self.used).min(input.len());
            self.buffer[self.used..self.used + count].copy_from_slice(&input[..count]);
            self.used += count;
            input = &input[count..];
            if self.used != 64 {
                return;
            }
            let block = self.buffer;
            self.block(&block);
            self.used = 0;
        }
        while input.len() >= 64 {
            self.block(input[..64].try_into().unwrap());
            input = &input[64..];
        }
        self.buffer[..input.len()].copy_from_slice(input);
        self.used = input.len();
    }
    fn finish(mut self) -> [u8; 16] {
        let length = self.bytes.wrapping_mul(8).to_le_bytes();
        let count = if self.used < 56 {
            56 - self.used
        } else {
            120 - self.used
        };
        let mut padding = [0; 64];
        padding[0] = 0x80;
        self.update(&padding[..count]);
        self.update(&length);
        core::array::from_fn(|i| self.state[i / 4].to_le_bytes()[i % 4])
    }
}

fn seed(digest: [u8; 16]) -> [u64; 2] {
    [
        u64::from_be_bytes(digest[..8].try_into().unwrap()),
        u64::from_be_bytes(digest[8..].try_into().unwrap()),
    ]
}

pub fn seed_from_hash(name: &str) -> [u64; 2] {
    let mut digest = Md5::new();
    digest.update(name.as_bytes());
    seed(digest.finish())
}

pub fn seed_from_hash_utf16(name: &[u16]) -> [u64; 2] {
    let mut digest = Md5::new();
    for point in char::decode_utf16(name.iter().copied()) {
        let mut bytes = [0; 4];
        // Java UTF-8 encoding replaces each malformed surrogate with '?'.
        digest.update(point.unwrap_or('?').encode_utf8(&mut bytes).as_bytes());
    }
    seed(digest.finish())
}
