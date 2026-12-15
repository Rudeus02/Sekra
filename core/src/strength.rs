//! Rough strength estimate for passwords the user typed themselves.
//! Generated passwords use the exact figure from [`crate::generator::entropy_bits`].

const COMMON: &[&str] = &[
    "password", "passw", "qwerty", "summer", "winter", "spring", "autumn", "admin", "welcome", "letmein",
    "dragon", "monkey", "football", "iloveyou", "sunshine", "master", "login", "hello", "test", "love", "user",
];
const SEQUENCES: &[&str] =
    &["abc", "bcd", "cde", "123", "234", "345", "456", "567", "678", "789", "qwe", "wer", "asd", "zxc"];

fn has_year(p: &str) -> bool {
    let b = p.as_bytes();
    b.windows(4).any(|w| {
        (w[0..2] == *b"19" || w[0..2] == *b"20") && w[2].is_ascii_digit() && w[3].is_ascii_digit()
    })
}

fn has_triple(p: &str) -> bool {
    let c: Vec<char> = p.chars().collect();
    c.windows(3).any(|w| w[0] == w[1] && w[1] == w[2])
}

/// Estimated entropy in bits.
pub fn estimate_bits(p: &str) -> f64 {
    if p.is_empty() {
        return 0.0;
    }
    let mut pool = 0u32;
    if p.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if p.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if p.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if p.chars().any(|c| !c.is_ascii_alphanumeric()) {
        pool += 32;
    }
    let low = p.to_lowercase();
    let mut len = p.chars().count() as i64;
    for w in COMMON {
        if low.contains(w) {
            len -= w.len() as i64 - 1;
        }
    }
    if has_year(p) {
        len -= 3;
    }
    if has_triple(p) {
        len -= 2;
    }
    if SEQUENCES.iter().any(|s| low.contains(s)) {
        len -= 2;
    }
    let mut uniq: Vec<char> = p.chars().collect();
    uniq.sort_unstable();
    uniq.dedup();
    let len = len.min(uniq.len() as i64 * 2).max(1);
    (pool as f64).log2() * len as f64
}

/// Label for a bit count.
pub fn grade(bits: f64) -> &'static str {
    match bits {
        b if b < 40.0 => "Weak",
        b if b < 60.0 => "Fair",
        b if b < 80.0 => "Good",
        b if b < 100.0 => "Strong",
        _ => "Very strong",
    }
}

/// Passwords below this are flagged as weak in the vault.
pub const WEAK_BELOW: f64 = 60.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_patterns_are_weak() {
        for p in ["Summer2024!", "qwerty123", "password", "aaaaaa", "Admin1234"] {
            assert!(estimate_bits(p) < WEAK_BELOW, "{p}: {}", estimate_bits(p));
        }
    }

    #[test]
    fn random_is_strong() {
        assert!(estimate_bits("@oPLgH,28&/8i5Zt") > 90.0);
        assert_eq!(grade(95.0), "Strong");
    }
}
