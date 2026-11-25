//! Deterministic, versioned Director-code strength rules (`CODE_STRENGTH_V1`).
//!
//! The rules are intentionally conservative and independent of any external dictionary service:
//! uniform bytes, long sequential runs, common weak words, and a minimum character-class count are
//! rejected. The score is consultative and never replaces the hard rules.

/// Version identifier persisted with proofs and notices.
pub const CODE_STRENGTH_POLICY_VERSION: &str = "CODE_STRENGTH_V1";

/// Minimum number of character classes (lower, upper, digit, other).
pub const MIN_CHARACTER_CLASSES: u8 = 2;

/// Longest ascending/descending byte run accepted before the code is considered sequential.
pub const MIN_SEQUENTIAL_RUN: usize = 4;

/// Short list of common weak words. Matching is case-insensitive and substring-based.
pub const WEAK_WORDS: [&str; 9] = [
    "password",
    "qwerty",
    "azerty",
    "admin",
    "letmein",
    "welcome",
    "123456",
    "000000",
    "motdepasse",
];

/// Blocking issue bits returned by [`assess_code`].
pub const ISSUE_UNIFORM: u8 = 1;
/// Long sequential run (`1234`, `abcd`, `4321`).
pub const ISSUE_SEQUENTIAL: u8 = 1 << 1;
/// Common weak word present.
pub const ISSUE_DICTIONARY: u8 = 1 << 2;
/// Fewer than [`MIN_CHARACTER_CLASSES`] character classes.
pub const ISSUE_CLASSES: u8 = 1 << 3;

/// Deterministic assessment of a candidate code.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct CodeStrength {
    /// Consultative score from `0` to `100`.
    pub score: u8,
    /// Bitmask of [`ISSUE_UNIFORM`], [`ISSUE_SEQUENTIAL`], [`ISSUE_DICTIONARY`], [`ISSUE_CLASSES`].
    pub issues: u8,
}

impl CodeStrength {
    /// Returns `true` when no blocking issue was found.
    #[must_use]
    pub const fn accepted(self) -> bool {
        self.issues == 0
    }
}

/// Assesses `code` with the versioned `CODE_STRENGTH_V1` rules.
#[must_use]
pub fn assess_code(code: &[u8]) -> CodeStrength {
    if code.is_empty() {
        return CodeStrength {
            score: 0,
            issues: ISSUE_UNIFORM | ISSUE_CLASSES,
        };
    }
    let mut issues = 0u8;
    if code.windows(2).all(|pair| pair[0] == pair[1]) {
        issues |= ISSUE_UNIFORM;
    }
    if has_sequential_run(code) {
        issues |= ISSUE_SEQUENTIAL;
    }
    let lower = code.iter().any(u8::is_ascii_lowercase);
    let upper = code.iter().any(u8::is_ascii_uppercase);
    let digit = code.iter().any(u8::is_ascii_digit);
    let other = code.iter().any(|byte| !byte.is_ascii_alphanumeric());
    let classes = u8::from(lower) + u8::from(upper) + u8::from(digit) + u8::from(other);
    if classes < MIN_CHARACTER_CLASSES {
        issues |= ISSUE_CLASSES;
    }
    let text = String::from_utf8_lossy(code).to_ascii_lowercase();
    if WEAK_WORDS.iter().any(|word| text.contains(word)) {
        issues |= ISSUE_DICTIONARY;
    }
    let length_bonus = u8::try_from(code.len().min(32))
        .unwrap_or(32)
        .saturating_mul(2);
    let class_bonus = classes.saturating_mul(8);
    let penalty = issues.count_ones().saturating_mul(15);
    let score = 20u8
        .saturating_add(length_bonus)
        .saturating_add(class_bonus)
        .saturating_sub(u8::try_from(penalty).unwrap_or(45))
        .min(100);
    CodeStrength { score, issues }
}

fn has_sequential_run(code: &[u8]) -> bool {
    let mut run = 1usize;
    for window in code.windows(2) {
        let ascending = window[1] == window[0].wrapping_add(1);
        let descending = window[1] == window[0].wrapping_sub(1);
        if ascending || descending {
            run += 1;
            if run >= MIN_SEQUENTIAL_RUN {
                return true;
            }
        } else {
            run = 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_code_is_accepted_with_a_consultative_score() {
        let assessment = assess_code(b"Dir#2026-Strong");
        assert!(assessment.accepted(), "{assessment:?}");
        assert!(assessment.score >= 50, "{assessment:?}");
    }

    #[test]
    fn weak_codes_are_rejected_by_the_versioned_rules() {
        for (code, issue) in [
            (b"aaaaaaaaaaaa".as_slice(), ISSUE_UNIFORM),
            (b"123456789012".as_slice(), ISSUE_SEQUENTIAL),
            (b"abcdefghijkl".as_slice(), ISSUE_SEQUENTIAL),
            (b"password1234".as_slice(), ISSUE_DICTIONARY),
            (b"qwerty123456".as_slice(), ISSUE_DICTIONARY),
        ] {
            let assessment = assess_code(code);
            assert!(!assessment.accepted(), "{code:?} {assessment:?}");
            assert_ne!(assessment.issues & issue, 0, "{code:?} {assessment:?}");
        }
    }

    #[test]
    fn a_single_character_class_is_rejected() {
        let assessment = assess_code(b"abcdefgh");
        assert_ne!(assessment.issues & ISSUE_CLASSES, 0, "{assessment:?}");
    }
}
