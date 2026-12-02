//! Tracking numbers, links and detection, driven by `fixtures/tracking.json`, which the PHP package runs too.

use laravel_turkiye_kargo::{Carrier, DriverStatus, detect, normalize, tracking_url};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../fixtures/tracking.json")).expect("the fixture should be valid JSON")
}

fn cases(name: &str) -> Vec<Value> {
    fixture()[name]
        .as_array()
        .unwrap_or_else(|| panic!("fixture section [{name}] should be an array"))
        .clone()
}

fn text(value: &Value, key: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("[{key}] should be a string in {value}"))
        .to_owned()
}

fn carrier(code: &str) -> Carrier {
    code.parse()
        .unwrap_or_else(|_| panic!("[{code}] should be a carrier code"))
}

#[test]
fn the_registry_matches_the_fixture() {
    let carriers = cases("carriers");

    assert_eq!(carriers.len(), Carrier::ALL.len());

    for (case, expected) in carriers.iter().zip(Carrier::ALL) {
        assert_eq!(text(case, "code"), expected.code());
        assert_eq!(text(case, "name"), expected.name());
        assert_eq!(text(case, "website"), expected.website());
        assert_eq!(text(case, "driver_status"), expected.driver_status().code());
        assert_eq!(expected.driver_status(), DriverStatus::Planned);

        let page = expected.tracking_page();

        assert_eq!(
            case["tracking_template"].as_str(),
            page.map(|page| page.template),
            "{}",
            expected.code()
        );
        assert_eq!(
            case["prefill"].as_bool(),
            page.map(|page| page.prefill),
            "{}",
            expected.code()
        );
        // A prefilling template carries the number once; a page URL carries none.
        if let Some(page) = page {
            assert_eq!(page.template.matches("{number}").count(), usize::from(page.prefill));
            assert!(page.template.starts_with("https://"));
        }
    }
}

#[test]
fn normalize_follows_the_fixture() {
    for case in cases("normalize") {
        let input = text(&case, "input");

        assert_eq!(normalize(&input).as_deref(), case["expected"].as_str(), "{input:?}");
    }
}

#[test]
fn tracking_urls_follow_the_fixture() {
    for case in cases("url") {
        let name = text(&case, "name");
        let url = tracking_url(carrier(&text(&case, "carrier")), &text(&case, "number"));

        assert_eq!(url.as_deref(), case["expected"].as_str(), "{name}");
    }
}

#[test]
fn detection_follows_the_fixture() {
    for case in cases("detect") {
        let name = text(&case, "name");
        let found: Vec<(String, u64)> = detect(&text(&case, "input"))
            .into_iter()
            .map(|candidate| (candidate.carrier.code().to_owned(), u64::from(candidate.confidence)))
            .collect();
        let expected: Vec<(String, u64)> = case["expected"]
            .as_array()
            .expect("expected should be an array")
            .iter()
            .map(|candidate| {
                (
                    text(candidate, "carrier"),
                    candidate["confidence"].as_u64().expect("confidence should be a number"),
                )
            })
            .collect();

        assert_eq!(found, expected, "{name}");
    }
}

#[test]
fn accepts_follows_the_fixture() {
    for case in cases("accepts") {
        let code = text(&case, "carrier");
        let number = text(&case, "number");

        assert_eq!(
            carrier(&code).accepts(&number),
            case["expected"].as_bool().expect("expected should be a bool"),
            "{code} {number}"
        );
    }
}

#[test]
fn detection_never_claims_certainty() {
    for case in cases("detect") {
        for candidate in detect(&text(&case, "input")) {
            assert!(candidate.confidence <= 90, "{}", text(&case, "name"));
        }
    }
}
