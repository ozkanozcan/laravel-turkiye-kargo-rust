//! The `TrackingNumber` validation rule.
#![cfg(feature = "laravel")]

mod common;

use laravel::validation::{Validate, ValidationError};
use laravel_turkiye_kargo::{Carrier, TrackingNumber};

#[derive(Validate)]
struct AnyNumber {
    #[validate(required, TrackingNumber::new())]
    number: String,
}

#[derive(Validate)]
struct YurticiNumber {
    #[validate(TrackingNumber::for_carrier(Carrier::Yurtici))]
    number: String,
}

#[derive(Validate)]
struct ByField {
    #[validate(TrackingNumber::with_carrier_field("carrier"))]
    number: String,
    carrier: Option<String>,
}

async fn messages<T: Validate + Sync>(input: T) -> Vec<String> {
    match input.validate().await {
        Ok(()) => Vec::new(),
        Err(ValidationError::Invalid(errors)) => errors
            .errors()
            .into_iter()
            .flat_map(|(_, messages)| messages.iter().map(|message| message.to_string()))
            .collect(),
        Err(ValidationError::Failed(error)) => panic!("validation failed: {error}"),
    }
}

#[tokio::test]
async fn any_valid_tracking_number_passes() {
    let app = common::configure().create();

    app.scope(async || {
        for number in ["1234567890", "1z 999 aa1 0123456784", "abc"] {
            assert!(
                messages(AnyNumber {
                    number: number.to_owned()
                })
                .await
                .is_empty(),
                "{number}"
            );
        }

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn bad_tracking_numbers_are_refused_with_a_reason() {
    let app = common::configure().create();

    app.scope(async || {
        assert_eq!(
            messages(AnyNumber {
                number: "12".to_owned()
            })
            .await,
            ["The number is not valid: it is too short (3 characters at least)."]
        );
        assert_eq!(
            messages(AnyNumber {
                number: "12-34".to_owned()
            })
            .await,
            ["The number is not valid: it may only contain letters and digits."]
        );
        assert_eq!(
            messages(AnyNumber { number: "1".repeat(41) }).await,
            ["The number is not valid: it is too long (40 characters at most)."]
        );
        // `required` handles blanks.
        assert_eq!(messages(AnyNumber { number: String::new() }).await.len(), 1);

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn a_fixed_carrier_applies_its_constraints() {
    let app = common::configure().create();

    app.scope(async || {
        assert!(
            messages(YurticiNumber {
                number: "1234567890123456".to_owned()
            })
            .await
            .is_empty()
        );
        assert_eq!(
            messages(YurticiNumber {
                number: "ABC123".to_owned()
            })
            .await,
            ["The number is not a Yurtiçi Kargo tracking number."]
        );
        assert_eq!(
            messages(YurticiNumber {
                number: "12345678901234567".to_owned()
            })
            .await
            .len(),
            1
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn the_carrier_can_come_from_another_field() {
    let app = common::configure().create();

    app.scope(async || {
        let case = |number: &str, carrier: Option<&str>| ByField {
            number: number.to_owned(),
            carrier: carrier.map(str::to_owned),
        };

        assert!(messages(case("ABC123", None)).await.is_empty());
        assert!(messages(case("ABC123", Some(""))).await.is_empty());
        assert!(messages(case("ABC123", Some("aras"))).await.is_empty());
        assert!(messages(case("1234567890", Some("yurtici"))).await.is_empty());
        assert_eq!(
            messages(case("ABC123", Some("yurtici"))).await,
            ["The number is not a Yurtiçi Kargo tracking number."]
        );
        assert_eq!(
            messages(case("ABC123", Some("fedex"))).await,
            ["The number cannot be checked: the carrier is unknown."]
        );

        Ok::<_, laravel::Error>(())
    })
    .await
    .unwrap();
}
