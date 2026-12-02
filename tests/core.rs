//! Statuses, request checks, the carrier registry helpers and the fake driver.

use std::sync::Arc;

use jiff::Timestamp;
use laravel_turkiye_kargo::{
    Address, Capabilities, Carrier, CarrierDriver, CashOnDelivery, FakeCall, FakeDriver, KargoError, LabelFormat,
    Parcel, Quote, QuoteRequest, ShipmentRequest, ShipmentStatus, Tracking, TrackingEvent, tracking,
};
use rust_decimal::Decimal;

fn money(value: &str) -> Decimal {
    value.parse().expect("the test amount should parse")
}

fn request() -> ShipmentRequest {
    ShipmentRequest::new(
        Address::new("Shop", "İstanbul", "Kadıköy", "Moda Cad. 1"),
        Address::new("Ayşe Yılmaz", "Ankara", "Çankaya", "Atatürk Blv. 2"),
        vec![Parcel::desi(money("2.5"))],
    )
    .reference("ORDER-1")
}

// carriers

#[test]
fn carrier_codes_round_trip() {
    for carrier in Carrier::ALL {
        assert_eq!(carrier.code().parse::<Carrier>(), Ok(carrier));
        assert_eq!(carrier.to_string(), carrier.code());
        assert_eq!(
            serde_json::to_string(&carrier).unwrap(),
            format!("\"{}\"", carrier.code())
        );
    }

    assert_eq!(" UPS_TR ".parse::<Carrier>(), Ok(Carrier::UpsTr));
    assert_eq!(
        "fedex".parse::<Carrier>(),
        Err(KargoError::UnknownCarrier("fedex".to_owned()))
    );
}

#[test]
fn the_registry_has_the_ten_codes_of_the_spec() {
    let codes: Vec<&str> = Carrier::ALL.iter().map(|carrier| carrier.code()).collect();

    assert_eq!(
        codes,
        [
            "yurtici",
            "aras",
            "mng",
            "ptt",
            "surat",
            "ups_tr",
            "hepsijet",
            "kolaygelsin",
            "sendeo",
            "trendyol_express"
        ]
    );
}

#[test]
fn tracking_number_validation_explains_itself() {
    assert_eq!(tracking::validate(" ab 12 ").as_deref(), Ok("AB12"));

    for (input, reason) in [
        ("", "it is empty"),
        ("  ", "it is empty"),
        ("ab", "it is too short (3 characters at least)"),
        ("1-2-3-4", "it may only contain letters and digits"),
    ] {
        assert_eq!(
            tracking::validate(input),
            Err(KargoError::InvalidTrackingNumber(reason)),
            "{input:?}"
        );
    }

    assert!(matches!(
        tracking::validate(&"1".repeat(41)),
        Err(KargoError::InvalidTrackingNumber(
            "it is too long (40 characters at most)"
        ))
    ));
}

// statuses

#[test]
fn every_status_has_labels_and_a_code_that_round_trips() {
    for status in ShipmentStatus::ALL {
        assert_eq!(status.code().parse::<ShipmentStatus>(), Ok(status));
        assert!(!status.label_en().is_empty());
        assert!(!status.label_tr().is_empty());
    }

    assert_eq!(ShipmentStatus::PickedUp.label_tr(), "Kabul edildi");
    assert_eq!(ShipmentStatus::InTransit.label_tr(), "Transferde");
    assert_eq!(ShipmentStatus::AtBranch.label_tr(), "Dağıtım şubesinde");
    assert_eq!(ShipmentStatus::OutForDelivery.label_tr(), "Dağıtımda");
    assert_eq!(ShipmentStatus::Delivered.label_tr(), "Teslim edildi");
    assert_eq!(ShipmentStatus::DeliveryFailed.label_tr(), "Teslim edilemedi");
    assert_eq!(ShipmentStatus::ReturnedToSender.label_tr(), "İade");
    assert_eq!(ShipmentStatus::OutForDelivery.label_en(), "Out for delivery");
    assert!("lost".parse::<ShipmentStatus>().is_err());
}

#[test]
fn only_delivered_returned_and_cancelled_are_final() {
    let finals: Vec<ShipmentStatus> = ShipmentStatus::ALL
        .into_iter()
        .filter(|status| status.is_final())
        .collect();

    assert_eq!(
        finals,
        [
            ShipmentStatus::Delivered,
            ShipmentStatus::ReturnedToSender,
            ShipmentStatus::Cancelled
        ]
    );
}

#[test]
fn tracking_sorts_timed_events_and_takes_the_last_status() {
    let early: Timestamp = "2026-12-01T08:00:00Z".parse().unwrap();
    let late: Timestamp = "2026-12-02T08:00:00Z".parse().unwrap();
    let tracking = Tracking::new(
        Carrier::Aras,
        "1234567890",
        vec![
            TrackingEvent::new(ShipmentStatus::Delivered, "D").at(late),
            TrackingEvent::new(ShipmentStatus::PickedUp, "P")
                .at(early)
                .location("Kadıköy"),
        ],
    );

    assert_eq!(tracking.status, ShipmentStatus::Delivered);
    assert_eq!(tracking.events[0].raw_status, "P");
    assert_eq!(tracking.events[0].location.as_deref(), Some("Kadıköy"));

    // Without times the order given is kept.
    let untimed = Tracking::new(
        Carrier::Aras,
        "1234567890",
        vec![
            TrackingEvent::new(ShipmentStatus::PickedUp, "P"),
            TrackingEvent::new(ShipmentStatus::InTransit, "T"),
        ],
    );

    assert_eq!(untimed.status, ShipmentStatus::InTransit);
    assert_eq!(untimed.events[0].raw_status, "P");
    assert_eq!(
        Tracking::new(Carrier::Aras, "123", vec![]).status,
        ShipmentStatus::Unknown
    );
}

// requests

#[test]
fn a_complete_request_is_valid() {
    assert_eq!(request().cash_on_delivery(money("129.50")).validate(), Ok(()));
}

#[test]
fn a_request_is_refused_with_the_first_problem() {
    let mut no_name = request();
    no_name.recipient.name = "  ".to_owned();
    let mut no_parcels = request();
    no_parcels.parcels.clear();
    let mut empty_parcel = request();
    empty_parcel.parcels = vec![Parcel::default()];
    let mut negative = request();
    negative.parcels = vec![Parcel::desi(money("-1"))];
    let long_reference = request().reference("x".repeat(65));

    for (request, message) in [
        (no_name, "Recipient name is required."),
        (no_parcels, "At least one parcel is required."),
        (empty_parcel, "A parcel needs desi or weight_kg."),
        (negative, "Parcel desi must be greater than zero."),
        (long_reference, "The reference may not be longer than 64 characters."),
    ] {
        assert_eq!(request.validate(), Err(KargoError::InvalidRequest(message.to_owned())));
    }
}

#[test]
fn cash_on_delivery_is_exact_money() {
    assert_eq!(CashOnDelivery::new(money("100")).currency, "TRY");
    assert!(CashOnDelivery::new(money("129.50")).validate().is_ok());
    // Trailing zeros are not extra places.
    assert!(CashOnDelivery::new(money("129.500")).validate().is_ok());
    assert!(CashOnDelivery::new(money("129.505")).validate().is_err());
    assert!(CashOnDelivery::new(Decimal::ZERO).validate().is_err());
    assert!(CashOnDelivery::new(money("-5")).validate().is_err());
    // No float rounding: 0.1 + 0.2 is exactly 0.3.
    assert_eq!(money("0.1") + money("0.2"), money("0.3"));
}

#[test]
fn money_serializes_as_a_string() {
    let json = serde_json::to_value(CashOnDelivery::new(money("129.50"))).unwrap();

    assert_eq!(json["amount"], "129.50");
    assert_eq!(json["currency"], "TRY");

    let back: CashOnDelivery = serde_json::from_str(r#"{"amount":"10.25"}"#).unwrap();

    assert_eq!(back.amount, money("10.25"));
    assert_eq!(back.currency, "TRY");
}

#[test]
fn a_quote_request_needs_provinces_and_parcels() {
    let valid = QuoteRequest {
        from_province: "İstanbul".to_owned(),
        to_province: "Ankara".to_owned(),
        parcels: vec![Parcel::desi(money("1")).weight_kg(money("0.4"))],
        cash_on_delivery: None,
    };

    assert!(valid.validate().is_ok());
    assert!(
        QuoteRequest {
            to_province: String::new(),
            ..valid.clone()
        }
        .validate()
        .is_err()
    );
    assert!(
        QuoteRequest {
            parcels: vec![],
            ..valid
        }
        .validate()
        .is_err()
    );
}

// the fake driver

#[tokio::test]
async fn the_fake_driver_creates_tracks_labels_and_cancels() {
    let driver = FakeDriver::new(Carrier::Yurtici);
    let shipment = driver.create_shipment(&request()).await.unwrap();

    assert_eq!(shipment.tracking_number, "FAKE0000000001");
    assert_eq!(shipment.reference.as_deref(), Some("ORDER-1"));
    assert_eq!(shipment.status, ShipmentStatus::Created);
    assert_eq!(
        driver.create_shipment(&request()).await.unwrap().tracking_number,
        "FAKE0000000002"
    );
    // Its numbers are valid tracking numbers.
    assert!(tracking::normalize(&shipment.tracking_number).is_some());

    let label = driver.label(&shipment.tracking_number).await.unwrap();

    assert_eq!(label.format, LabelFormat::Pdf);
    assert!(label.content.starts_with(b"%PDF"));
    assert_eq!(format!("{label:?}"), "Label { format: Pdf, bytes: 19 }");

    let tracking = driver.track(&shipment.tracking_number).await.unwrap();

    assert_eq!(tracking.carrier, Carrier::Yurtici);
    assert_eq!(tracking.status, ShipmentStatus::Created);

    driver.cancel(&shipment.tracking_number).await.unwrap();

    assert_eq!(
        driver.track(&shipment.tracking_number).await.unwrap().status,
        ShipmentStatus::Cancelled
    );
    assert_eq!(driver.track_calls(&shipment.tracking_number), 2);
    assert!(matches!(driver.calls()[0], FakeCall::CreateShipment(Some(_))));
}

#[tokio::test]
async fn the_fake_driver_cannot_cancel_a_collected_shipment() {
    let driver = FakeDriver::new(Carrier::Aras);

    driver.script("1234567890", vec![TrackingEvent::new(ShipmentStatus::PickedUp, "P")]);

    assert!(matches!(
        driver.cancel("1234567890").await,
        Err(KargoError::InvalidRequest(_))
    ));
    assert_eq!(
        driver.track("missing").await,
        Err(KargoError::NotFound("missing".to_owned()))
    );
}

#[tokio::test]
async fn the_fake_driver_scripts_events_and_fails_on_demand() {
    let driver = FakeDriver::new(Carrier::Aras);

    driver.push_event("1234567890", TrackingEvent::new(ShipmentStatus::PickedUp, "P"));
    driver.push_event("1234567890", TrackingEvent::new(ShipmentStatus::InTransit, "T"));

    assert_eq!(
        driver.track("1234567890").await.unwrap().status,
        ShipmentStatus::InTransit
    );

    driver.fail_next("carrier is down");

    assert_eq!(
        driver.track("1234567890").await,
        Err(KargoError::Driver("carrier is down".to_owned()))
    );
    // The failure is used up.
    assert!(driver.track("1234567890").await.is_ok());
}

#[tokio::test]
async fn capabilities_are_optional() {
    let driver = FakeDriver::new(Carrier::Ptt).with_capabilities(Capabilities {
        track: true,
        ..Capabilities::NONE
    });

    assert!(driver.capabilities().track);
    assert_eq!(
        driver.cancel("123").await,
        Err(KargoError::Unsupported {
            carrier: Carrier::Ptt,
            capability: "cancel"
        })
    );
    assert_eq!(
        driver.create_shipment(&request()).await,
        Err(KargoError::Unsupported {
            carrier: Carrier::Ptt,
            capability: "create_shipment"
        })
    );
    assert_eq!(
        KargoError::Unsupported {
            carrier: Carrier::Ptt,
            capability: "cancel"
        }
        .to_string(),
        "The ptt driver does not support cancel."
    );
}

#[tokio::test]
async fn the_fake_driver_quotes_and_validates() {
    let query = QuoteRequest {
        from_province: "İstanbul".to_owned(),
        to_province: "Ankara".to_owned(),
        parcels: vec![Parcel::desi(money("3"))],
        cash_on_delivery: None,
    };
    let default = FakeDriver::new(Carrier::Sendeo).quote(&query).await.unwrap();

    assert_eq!(default[0].amount, money("50.00"));
    assert_eq!(default[0].currency, "TRY");

    let custom = FakeDriver::new(Carrier::Sendeo).with_quotes(vec![Quote {
        carrier: Carrier::Sendeo,
        amount: money("12.34"),
        currency: "TRY".to_owned(),
        estimated_days: None,
    }]);

    assert_eq!(custom.quote(&query).await.unwrap()[0].amount, money("12.34"));
    assert!(
        custom
            .quote(&QuoteRequest {
                parcels: vec![],
                ..query
            })
            .await
            .is_err()
    );
}

#[tokio::test]
async fn drivers_work_as_trait_objects() {
    let driver: Arc<dyn CarrierDriver> = Arc::new(FakeDriver::new(Carrier::Mng));

    assert_eq!(driver.carrier(), Carrier::Mng);
    assert!(driver.create_shipment(&request()).await.is_ok());
}
