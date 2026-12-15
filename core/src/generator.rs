//! Password generator.
//!
//! A password is built from sets of four characters: one lowercase letter, one
//! uppercase letter, one digit and one symbol. A 12-character password is three
//! sets, a 16-character password four. When the length is not a multiple of
//! four, the remaining characters come from different, randomly chosen groups.
//! Everything is then shuffled. All randomness comes from the operating
//! system's CSPRNG, with unbiased range sampling.

use rand::{rngs::OsRng, seq::SliceRandom, Rng};
use serde::{Deserialize, Serialize};

pub const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
pub const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub const DIGITS: &str = "0123456789";
pub const DEFAULT_SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?/~";
pub const LOOKALIKES: &str = "lIO0o1|";
pub const MIN_LEN: usize = 4;
pub const MAX_LEN: usize = 128;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GenOptions {
    pub length: usize,
    pub avoid_lookalikes: bool,
    pub symbols: String,
}

impl Default for GenOptions {
    fn default() -> Self {
        Self { length: 16, avoid_lookalikes: false, symbols: DEFAULT_SYMBOLS.into() }
    }
}

fn keep(c: char, avoid: bool) -> bool {
    !avoid || !LOOKALIKES.contains(c)
}

/// The four character groups: lowercase, uppercase, digits, symbols.
pub fn pools(o: &GenOptions) -> [Vec<char>; 4] {
    let f = |s: &str| s.chars().filter(|&c| keep(c, o.avoid_lookalikes)).collect::<Vec<_>>();
    let mut sym: Vec<char> = Vec::new();
    for c in o.symbols.chars() {
        if c.is_ascii_graphic() && !c.is_ascii_alphanumeric() && keep(c, o.avoid_lookalikes) && !sym.contains(&c) {
            sym.push(c);
        }
    }
    if sym.is_empty() {
        sym = f(DEFAULT_SYMBOLS);
    }
    [f(LOWER), f(UPPER), f(DIGITS), sym]
}

pub fn clamp_len(n: usize) -> usize {
    n.clamp(MIN_LEN, MAX_LEN)
}

/// How many characters of each group a password of this length gets
/// (the extra characters are listed first; which groups get them is random).
fn counts(len: usize) -> [usize; 4] {
    let full = len / 4;
    let mut n = [full; 4];
    for slot in n.iter_mut().take(len % 4) {
        *slot += 1;
    }
    n
}

pub fn generate(o: &GenOptions) -> String {
    let len = clamp_len(o.length);
    let p = pools(o);
    let mut groups: Vec<usize> = Vec::with_capacity(len);
    for _ in 0..len / 4 {
        groups.extend_from_slice(&[0, 1, 2, 3]);
    }
    let mut extra = [0usize, 1, 2, 3];
    extra.shuffle(&mut OsRng);
    groups.extend_from_slice(&extra[..len % 4]);

    let mut chars: Vec<char> = groups.iter().map(|&g| p[g][OsRng.gen_range(0..p[g].len())]).collect();
    chars.shuffle(&mut OsRng);
    chars.into_iter().collect()
}

fn log2_fact(n: usize) -> f64 {
    (2..=n).map(|i| (i as f64).log2()).sum()
}

/// Entropy in bits of a password produced by [`generate`] with these options:
/// the choice of each character within its group plus the number of distinct
/// arrangements of the groups.
pub fn entropy_bits(o: &GenOptions) -> f64 {
    let len = clamp_len(o.length);
    let p = pools(o);
    let n = counts(len);
    let mut bits = log2_fact(len);
    for (k, pool) in n.iter().zip(p.iter()) {
        bits += *k as f64 * (pool.len() as f64).log2() - log2_fact(*k);
    }
    let rem = len % 4;
    if rem > 0 {
        bits += ([1.0, 4.0, 6.0, 4.0][rem] as f64).log2();
    }
    bits
}

/// Which group a character belongs to: 0 lowercase, 1 uppercase, 2 digit, 3 symbol.
pub fn group_of(c: char) -> usize {
    if c.is_ascii_lowercase() {
        0
    } else if c.is_ascii_uppercase() {
        1
    } else if c.is_ascii_digit() {
        2
    } else {
        3
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(p: &str) -> [usize; 4] {
        let mut t = [0; 4];
        p.chars().for_each(|c| t[group_of(c)] += 1);
        t
    }

    #[test]
    fn sets_of_four() {
        for (len, want) in [(4, 1), (8, 2), (12, 3), (16, 4), (32, 8), (128, 32)] {
            let p = generate(&GenOptions { length: len, ..Default::default() });
            assert_eq!(p.chars().count(), len);
            assert_eq!(tally(&p), [want; 4], "{p}");
        }
    }

    #[test]
    fn remainder_goes_to_different_groups() {
        for _ in 0..200 {
            let p = generate(&GenOptions { length: 15, ..Default::default() });
            let t = tally(&p);
            assert_eq!(t.iter().sum::<usize>(), 15);
            assert_eq!(t.iter().filter(|&&k| k == 4).count(), 3);
            assert_eq!(t.iter().filter(|&&k| k == 3).count(), 1);
        }
    }

    #[test]
    fn length_is_clamped() {
        assert_eq!(generate(&GenOptions { length: 1, ..Default::default() }).len(), MIN_LEN);
        assert_eq!(generate(&GenOptions { length: 999, ..Default::default() }).len(), MAX_LEN);
    }

    #[test]
    fn lookalikes_and_custom_symbols() {
        let o = GenOptions { length: 64, avoid_lookalikes: true, symbols: "|!a1 ".into() };
        for _ in 0..50 {
            let p = generate(&o);
            assert!(!p.chars().any(|c| LOOKALIKES.contains(c)), "{p}");
            assert!(p.chars().filter(|&c| group_of(c) == 3).all(|c| c == '!'), "{p}");
        }
        // only invalid symbols given: falls back to the defaults
        let p = pools(&GenOptions { symbols: "abc".into(), ..Default::default() });
        assert_eq!(p[3].len(), DEFAULT_SYMBOLS.len());
    }

    #[test]
    fn passwords_differ() {
        let o = GenOptions::default();
        assert_ne!(generate(&o), generate(&o));
    }

    #[test]
    fn entropy_is_sane() {
        let b16 = entropy_bits(&GenOptions::default());
        assert!(b16 > 90.0 && b16 < 105.0, "{b16}");
        let b12 = entropy_bits(&GenOptions { length: 12, ..Default::default() });
        assert!(b12 < b16);
    }
}
