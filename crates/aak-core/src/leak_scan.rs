//! Deterministic pre-export leak scan (`SEC-12`).
//!
//! Two independent stages:
//! 1. known token/key markers and high-entropy non-hex tokens, with an exact allowlist;
//! 2. active-secret substring checks implemented by the opaque secret slab.
//!
//! Pure hex tokens are ignored here because the report legitimately contains many SHA-256
//! digests; active secrets are checked separately (raw and hex-encoded) by the slab.

/// Marker families that must never appear in a deliverable.
pub const TOKEN_MARKERS: [&str; 6] = [
    "Dir#",
    "Auditor#",
    "EXPORT-SECRET",
    "PRIVATE KEY",
    "AKIA",
    "ghp_",
];

/// Minimum length of a non-hex token considered for entropy analysis.
pub const MIN_ENTROPY_TOKEN: usize = 28;

/// Shannon entropy threshold (bits per character) for a non-hex token.
pub const MIN_ENTROPY_BITS: f64 = 4.5;

/// Why a text was rejected.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeakKind {
    /// A known marker (`Dir#`, `Auditor#`, `PRIVATE KEY`, ...).
    Marker,
    /// A long, high-entropy non-hex token outside the allowlist.
    HighEntropyToken,
}

/// Scans `text` for structural leaks, ignoring exact allowlisted tokens.
#[must_use]
pub fn scan_text(text: &str, allowlist: &[String]) -> Option<LeakKind> {
    if TOKEN_MARKERS.iter().any(|marker| text.contains(marker)) {
        return Some(LeakKind::Marker);
    }
    for token in tokens(text) {
        if token.len() < MIN_ENTROPY_TOKEN || allowlist.iter().any(|allowed| allowed == token) {
            continue;
        }
        if token.chars().all(|character| character.is_ascii_hexdigit()) {
            continue;
        }
        if entropy(token.as_bytes()) >= MIN_ENTROPY_BITS {
            return Some(LeakKind::HighEntropyToken);
        }
    }
    None
}

fn tokens(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| {
        !(character.is_ascii_alphanumeric() || matches!(character, '+' | '/' | '=' | '_' | '-'))
    })
    .filter(|token| !token.is_empty())
}

fn entropy(bytes: &[u8]) -> f64 {
    if bytes.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &byte in bytes {
        counts[byte as usize] += 1;
    }
    let length = bytes.len() as f64;
    counts
        .iter()
        .filter(|count| **count > 0)
        .map(|count| {
            let probability = *count as f64 / length;
            -probability * probability.log2()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_are_rejected_without_echoing_the_value() {
        assert_eq!(
            scan_text("justification Dir#2026-Strong", &[]),
            Some(LeakKind::Marker)
        );
        assert_eq!(
            scan_text("prefix PRIVATE KEY suffix", &[]),
            Some(LeakKind::Marker)
        );
        assert_eq!(
            scan_text("token ghp_abcdefghijklmnop", &[]),
            Some(LeakKind::Marker)
        );
    }

    #[test]
    fn long_hex_digests_are_allowed_but_high_entropy_tokens_are_not() {
        let digest = "a".repeat(64);
        assert_eq!(scan_text(&digest, &[]), None);
        let token = "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6";
        assert_eq!(scan_text(token, &[]), Some(LeakKind::HighEntropyToken));
        assert_eq!(
            scan_text(token, &[token.to_owned()]),
            None,
            "an exact allowlisted token is accepted"
        );
    }

    #[test]
    fn ordinary_report_text_is_not_flagged() {
        let text = "Couverture hôte 18/26 · règle 12 · réserve 801 · 192.168.50.30";
        assert_eq!(scan_text(text, &[]), None);
    }
}
