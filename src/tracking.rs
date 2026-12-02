//! Tracking numbers: normalization, public tracking links and carrier detection.
//!
//! The cases in `fixtures/tracking.json` drive the tests; the PHP package runs the same file.

use serde::{Deserialize, Serialize};

use crate::carrier::{Carrier, NUMBER_PLACEHOLDER};
use crate::error::{KargoError, Result};

/// The shortest tracking number accepted after normalization.
pub const MIN_LEN: usize = 3;
/// The longest tracking number accepted after normalization.
pub const MAX_LEN: usize = 40;

/// Normalizes a tracking number as users paste it: ASCII whitespace is removed and letters are upper-cased.
///
/// Returns `None` unless what remains is 3 to 40 ASCII letters and digits. Non-ASCII spaces, hyphens and other
/// punctuation are not stripped, so such input is rejected rather than guessed at.
#[must_use]
pub fn normalize(input: &str) -> Option<String> {
    let number: String = input
        .chars()
        .filter(|character| !matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}'))
        .map(|character| character.to_ascii_uppercase())
        .collect();

    ((MIN_LEN..=MAX_LEN).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        .then_some(number)
}

/// Like [`normalize`], with the reason when the number is refused.
///
/// # Errors
///
/// [`KargoError::InvalidTrackingNumber`] when the number is empty, too short or long, or has characters other than
/// letters and digits.
pub fn validate(input: &str) -> Result<String> {
    if let Some(number) = normalize(input) {
        return Ok(number);
    }

    let stripped: String = input
        .chars()
        .filter(|character| !character.is_ascii_whitespace())
        .collect();

    Err(KargoError::InvalidTrackingNumber(if stripped.is_empty() {
        "it is empty"
    } else if stripped.chars().count() < MIN_LEN {
        "it is too short (3 characters at least)"
    } else if stripped.chars().count() > MAX_LEN {
        "it is too long (40 characters at most)"
    } else {
        "it may only contain letters and digits"
    }))
}

/// The public tracking page for a number, for the carrier's own website.
///
/// Returns `None` when the number is invalid (see [`normalize`]) or the carrier has no verified page. For a page that
/// cannot be prefilled (`TrackingPage::prefill` is `false`) the page URL is returned without the number.
#[must_use]
pub fn tracking_url(carrier: Carrier, number: &str) -> Option<String> {
    let number = normalize(number)?;
    let page = carrier.tracking_page()?;

    Some(if page.prefill {
        page.template.replace(NUMBER_PLACEHOLDER, &number)
    } else {
        page.template.to_owned()
    })
}

/// A carrier a tracking number may belong to, with how sure the guess is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Candidate {
    /// The carrier.
    pub carrier: Carrier,
    /// How likely it is, from 1 to 90 (percent). Never above 90: formats are mostly undocumented.
    pub confidence: u8,
}

/// One detection rule, listed in `data/SOURCES.md` with its source.
struct Rule {
    carrier: Carrier,
    confidence: u8,
    matches: fn(&str) -> bool,
}

fn digits(number: &str) -> bool {
    number.bytes().all(|byte| byte.is_ascii_digit())
}

const RULES: [Rule; 7] = [
    // UPS: "1Z" followed by 16 letters or digits.
    Rule {
        carrier: Carrier::UpsTr,
        confidence: 85,
        matches: |number| number.len() == 18 && number.starts_with("1Z"),
    },
    // UPU S10 with Turkey's country code: two letters, nine digits, "TR".
    Rule {
        carrier: Carrier::Ptt,
        confidence: 85,
        matches: |number| {
            let bytes = number.as_bytes();

            bytes.len() == 13
                && bytes[..2].iter().all(u8::is_ascii_alphabetic)
                && digits(&number[2..11])
                && &number[11..] == "TR"
        },
    },
    // MNG / DHL eCommerce: the shipment number field of the tracking form takes 12 characters.
    Rule {
        carrier: Carrier::Mng,
        confidence: 40,
        matches: |number| number.len() == 12 && digits(number),
    },
    // Yurtici: the tracking form is a number field of at most 16 digits.
    Rule {
        carrier: Carrier::Yurtici,
        confidence: 30,
        matches: |number| (10..=16).contains(&number.len()) && digits(number),
    },
    // Aras: observed, unverified.
    Rule {
        carrier: Carrier::Aras,
        confidence: 20,
        matches: |number| (10..=13).contains(&number.len()) && digits(number),
    },
    // Surat: observed, unverified.
    Rule {
        carrier: Carrier::Surat,
        confidence: 15,
        matches: |number| (10..=12).contains(&number.len()) && digits(number),
    },
    // Trendyol Express: observed, unverified.
    Rule {
        carrier: Carrier::TrendyolExpress,
        confidence: 35,
        matches: |number| number.len() == 13 && number.starts_with('7') && digits(number),
    },
];

/// Guesses which carriers a tracking number may belong to, most likely first.
///
/// The rules are conservative heuristics from observable formats (see `data/SOURCES.md`), not a guarantee: the same
/// digits may fit several carriers, so several candidates come back, and none is above 90. An invalid number (see
/// [`normalize`]) or one that fits no rule gives an empty list. When the carrier is known, pass it instead.
#[must_use]
pub fn detect(number: &str) -> Vec<Candidate> {
    let Some(number) = normalize(number) else {
        return Vec::new();
    };

    let mut candidates: Vec<Candidate> = RULES
        .iter()
        .filter(|rule| (rule.matches)(&number))
        .map(|rule| Candidate {
            carrier: rule.carrier,
            confidence: rule.confidence,
        })
        .collect();

    // Stable: equal confidence keeps registry order.
    candidates.sort_by_key(|candidate| std::cmp::Reverse(candidate.confidence));

    candidates
}
