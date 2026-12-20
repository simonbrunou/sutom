use std::{ops::RangeInclusive, sync::LazyLock};

const ANSWER_WORDS: &str = include_str!("../../../data/dictionary.txt");
const MAX_LENGTH: usize = 8;
const LENGTHS: RangeInclusive<usize> = 5..=MAX_LENGTH;

static ANSWERS: LazyLock<Vec<&str>> = LazyLock::new(|| {
    let mut words: Vec<_> = ANSWER_WORDS.lines().filter(|w| is_word(w)).collect();
    let mut seed = 0x0507_0705_u32;
    for i in (1..words.len()).rev() {
        // floor(random / 2^32 * (i + 1)), without a floating point conversion.
        let j = (u64::from(mulberry32(&mut seed)) * (i as u64 + 1)) >> 32;
        words.swap(i, j as usize);
    }
    words
});

// Match Math.imul and unsigned shifts in the original puzzle generator.
fn mulberry32(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_add(0x6d2b_79f5);
    let mut t = (*seed ^ (*seed >> 15)).wrapping_mul(*seed | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    t ^ (t >> 14)
}

pub(crate) fn is_word(word: &str) -> bool {
    LENGTHS.contains(&word.len()) && word.bytes().all(|b| b.is_ascii_uppercase())
}

pub fn answer(day: i32) -> &'static str {
    ANSWERS[day.rem_euclid(ANSWERS.len() as i32) as usize]
}

pub(crate) fn answer_position(word: &str) -> Option<i32> {
    ANSWERS.iter().position(|&w| w == word).map(|i| i as i32)
}

pub fn day_index(midnight_ms: i64, epoch_ms: i64) -> i32 {
    (midnight_ms - epoch_ms).div_euclid(86_400_000) as i32
}

/// Store words together as eight-byte entries, with zero padding for shorter words.
pub struct GuessList(Vec<[u8; MAX_LENGTH]>);

impl GuessList {
    pub fn parse(text: &str) -> Option<Self> {
        let mut words: Vec<_> = text.lines().filter_map(|s| Self::entry(s.trim())).collect();
        words.sort_unstable();
        (!words.is_empty()).then_some(Self(words))
    }

    pub fn contains(&self, word: &str) -> bool {
        Self::entry(word).is_some_and(|entry| self.0.binary_search(&entry).is_ok())
    }

    fn entry(word: &str) -> Option<[u8; MAX_LENGTH]> {
        if !LENGTHS.contains(&word.len()) || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
            return None;
        }
        let mut bytes = [0; MAX_LENGTH];
        bytes[..word.len()].copy_from_slice(word.as_bytes());
        bytes.make_ascii_uppercase();
        Some(bytes)
    }
}
