//! Request and response types of the driver framework. Money is a [`Decimal`], never a float.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::carrier::Carrier;
use crate::error::{KargoError, Result};
use crate::status::ShipmentStatus;

fn invalid(message: impl Into<String>) -> KargoError {
    KargoError::InvalidRequest(message.into())
}

fn require(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(invalid(format!("{field} is required.")));
    }

    Ok(())
}

fn default_country() -> String {
    "TR".to_owned()
}

fn default_currency() -> String {
    "TRY".to_owned()
}

/// A sender or recipient address. Province and district are the names as Turkey writes them (for example
/// `İstanbul`, `Kadıköy`); an application that uses `laravel-turkiye` may fill them from its tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// The person or company.
    pub name: String,
    /// A phone number, as the carrier needs it for delivery.
    pub phone: Option<String>,
    /// An e-mail address.
    pub email: Option<String>,
    /// The province (il).
    pub province: String,
    /// The district (ilçe).
    pub district: String,
    /// The neighborhood (mahalle).
    pub neighborhood: Option<String>,
    /// Street, building and door.
    pub address_line: String,
    /// The postal code.
    pub postal_code: Option<String>,
    /// The ISO 3166-1 alpha-2 country code. `TR` by default.
    #[serde(default = "default_country")]
    pub country: String,
}

impl Address {
    /// An address in Turkey with the required fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        province: impl Into<String>,
        district: impl Into<String>,
        address_line: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            phone: None,
            email: None,
            province: province.into(),
            district: district.into(),
            neighborhood: None,
            address_line: address_line.into(),
            postal_code: None,
            country: default_country(),
        }
    }

    /// Checks the required fields.
    ///
    /// # Errors
    ///
    /// [`KargoError::InvalidRequest`] naming the first empty field.
    pub fn validate(&self, role: &str) -> Result<()> {
        require(&self.name, &format!("{role} name"))?;
        require(&self.province, &format!("{role} province"))?;
        require(&self.district, &format!("{role} district"))?;
        require(&self.address_line, &format!("{role} address line"))?;
        require(&self.country, &format!("{role} country"))
    }
}

/// One parcel: its volume in desi, its weight in kg, or both.
///
/// Desi is the carriers' volumetric unit: width x length x height in cm divided by 3000.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Parcel {
    /// Volumetric weight in desi.
    pub desi: Option<Decimal>,
    /// Weight in kilograms.
    pub weight_kg: Option<Decimal>,
    /// What is inside, when the carrier asks.
    pub description: Option<String>,
}

impl Parcel {
    /// A parcel of this many desi.
    #[must_use]
    pub fn desi(desi: Decimal) -> Self {
        Self {
            desi: Some(desi),
            ..Self::default()
        }
    }

    /// Sets the weight.
    #[must_use]
    pub const fn weight_kg(mut self, weight_kg: Decimal) -> Self {
        self.weight_kg = Some(weight_kg);

        self
    }

    /// Checks that desi or weight is given and positive.
    ///
    /// # Errors
    ///
    /// [`KargoError::InvalidRequest`] when neither is given or one is not positive.
    pub fn validate(&self) -> Result<()> {
        if self.desi.is_none() && self.weight_kg.is_none() {
            return Err(invalid("A parcel needs desi or weight_kg."));
        }

        for (field, value) in [("desi", self.desi), ("weight_kg", self.weight_kg)] {
            if value.is_some_and(|value| value <= Decimal::ZERO) {
                return Err(invalid(format!("Parcel {field} must be greater than zero.")));
            }
        }

        Ok(())
    }
}

/// Cash on delivery (kapıda ödeme): the carrier collects `amount` from the recipient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CashOnDelivery {
    /// The amount to collect, at most two decimal places.
    pub amount: Decimal,
    /// The ISO 4217 currency code. `TRY` by default.
    #[serde(default = "default_currency")]
    pub currency: String,
}

impl CashOnDelivery {
    /// An amount in Turkish lira.
    #[must_use]
    pub fn new(amount: Decimal) -> Self {
        Self {
            amount,
            currency: default_currency(),
        }
    }

    /// Checks the amount is positive with at most two decimal places.
    ///
    /// # Errors
    ///
    /// [`KargoError::InvalidRequest`] otherwise.
    pub fn validate(&self) -> Result<()> {
        if self.amount <= Decimal::ZERO {
            return Err(invalid("The cash on delivery amount must be greater than zero."));
        }

        if self.amount.normalize().scale() > 2 {
            return Err(invalid(
                "The cash on delivery amount may have two decimal places at most.",
            ));
        }

        require(&self.currency, "cash on delivery currency")
    }
}

/// What a driver needs to create a shipment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipmentRequest {
    /// Where the parcels are collected.
    pub sender: Address,
    /// Where they go.
    pub recipient: Address,
    /// The parcels, at least one.
    pub parcels: Vec<Parcel>,
    /// Cash on delivery, if the recipient pays.
    pub cash_on_delivery: Option<CashOnDelivery>,
    /// Your own reference, such as the order number (64 characters at most).
    pub reference: Option<String>,
}

impl ShipmentRequest {
    /// A request without cash on delivery or reference.
    #[must_use]
    pub const fn new(sender: Address, recipient: Address, parcels: Vec<Parcel>) -> Self {
        Self {
            sender,
            recipient,
            parcels,
            cash_on_delivery: None,
            reference: None,
        }
    }

    /// Sets cash on delivery.
    #[must_use]
    pub fn cash_on_delivery(mut self, amount: Decimal) -> Self {
        self.cash_on_delivery = Some(CashOnDelivery::new(amount));

        self
    }

    /// Sets the reference.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());

        self
    }

    /// Checks addresses, parcels, cash on delivery and reference.
    ///
    /// # Errors
    ///
    /// [`KargoError::InvalidRequest`] with the first problem.
    pub fn validate(&self) -> Result<()> {
        self.sender.validate("Sender")?;
        self.recipient.validate("Recipient")?;

        if self.parcels.is_empty() {
            return Err(invalid("At least one parcel is required."));
        }

        self.parcels.iter().try_for_each(Parcel::validate)?;

        if let Some(cash) = &self.cash_on_delivery {
            cash.validate()?;
        }

        if self
            .reference
            .as_deref()
            .is_some_and(|reference| reference.chars().count() > 64)
        {
            return Err(invalid("The reference may not be longer than 64 characters."));
        }

        Ok(())
    }
}

/// A shipment a carrier created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shipment {
    /// The carrier.
    pub carrier: Carrier,
    /// The number to track it with.
    pub tracking_number: String,
    /// The reference of the request, echoed.
    pub reference: Option<String>,
    /// Its status, normally `Created`.
    pub status: ShipmentStatus,
}

/// The format of a [`Label`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LabelFormat {
    /// A PDF document.
    Pdf,
    /// ZPL for thermal printers.
    Zpl,
    /// A PNG image.
    Png,
}

/// A shipping label.
#[derive(Clone, PartialEq, Eq)]
pub struct Label {
    /// The file format.
    pub format: LabelFormat,
    /// The file content.
    pub content: Vec<u8>,
}

impl std::fmt::Debug for Label {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Label")
            .field("format", &self.format)
            .field("bytes", &self.content.len())
            .finish()
    }
}

/// What a driver needs to price a shipment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuoteRequest {
    /// The sender's province.
    pub from_province: String,
    /// The recipient's province.
    pub to_province: String,
    /// The parcels, at least one.
    pub parcels: Vec<Parcel>,
    /// Cash on delivery, which carriers charge extra for.
    pub cash_on_delivery: Option<CashOnDelivery>,
}

impl QuoteRequest {
    /// Checks provinces, parcels and cash on delivery.
    ///
    /// # Errors
    ///
    /// [`KargoError::InvalidRequest`] with the first problem.
    pub fn validate(&self) -> Result<()> {
        require(&self.from_province, "from_province")?;
        require(&self.to_province, "to_province")?;

        if self.parcels.is_empty() {
            return Err(invalid("At least one parcel is required."));
        }

        self.parcels.iter().try_for_each(Parcel::validate)?;

        self.cash_on_delivery.as_ref().map_or(Ok(()), CashOnDelivery::validate)
    }
}

/// A price a carrier quoted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quote {
    /// The carrier.
    pub carrier: Carrier,
    /// The price.
    pub amount: Decimal,
    /// The ISO 4217 currency code.
    pub currency: String,
    /// Estimated delivery time in days, when the carrier says.
    pub estimated_days: Option<u8>,
}
