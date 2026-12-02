use ::laravel::validation::{Field, RuleError, ValidationRule};

use crate::Carrier;

/// Where a [`TrackingNumber`] rule gets the carrier from.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CarrierSource {
    Any,
    Fixed(Carrier),
    Field(String),
}

/// Validation rule for a tracking number, optionally for one carrier.
///
/// Without a carrier it checks the shape every tracking number has: 3 to 40 letters and digits once whitespace is
/// removed ([`crate::normalize`]). With a carrier it also applies the constraints that carrier's tracking form states
/// ([`Carrier::accepts`]). The carrier may be fixed, or read from another field of the same input.
///
/// ```ignore
/// #[derive(Validate)]
/// struct TrackRequest {
///     #[validate(required, TrackingNumber::with_carrier_field("carrier"))]
///     number: String,
///     carrier: Option<String>,
/// }
/// ```
///
/// Missing and blank values are skipped like with the built-in rules; add `required` to refuse them. A carrier field
/// that is missing or empty means "any carrier"; a code outside the registry fails validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackingNumber {
    carrier: CarrierSource,
}

impl TrackingNumber {
    /// Any tracking number.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            carrier: CarrierSource::Any,
        }
    }

    /// A tracking number of this carrier.
    #[must_use]
    pub const fn for_carrier(carrier: Carrier) -> Self {
        Self {
            carrier: CarrierSource::Fixed(carrier),
        }
    }

    /// A tracking number of the carrier named by another field (a snake_case code).
    #[must_use]
    pub fn with_carrier_field(field: impl Into<String>) -> Self {
        Self {
            carrier: CarrierSource::Field(field.into()),
        }
    }
}

impl Default for TrackingNumber {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidationRule for TrackingNumber {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(number) = field.value.and_then(|value| value.as_str()) else {
            return Err(field.reject("The :attribute field must be a tracking number."));
        };

        if let Err(error) = crate::tracking::validate(number) {
            return Err(field.reject(
                ::laravel::validation::Message::new("The :attribute is not valid: :reason.").with(
                    "reason",
                    error
                        .to_string()
                        .trim_start_matches("Invalid tracking number: ")
                        .trim_end_matches('.'),
                ),
            ));
        }

        let carrier = match &self.carrier {
            CarrierSource::Any => None,
            CarrierSource::Fixed(carrier) => Some(*carrier),
            CarrierSource::Field(other) => {
                match field
                    .get(other)
                    .and_then(|value| value.as_str())
                    .map(str::trim)
                    .filter(|code| !code.is_empty())
                {
                    None => None,
                    Some(code) => match code.parse::<Carrier>() {
                        Ok(carrier) => Some(carrier),
                        Err(_) => return Err(field.reject("The :attribute cannot be checked: the carrier is unknown.")),
                    },
                }
            }
        };

        match carrier {
            Some(carrier) if !carrier.accepts(number) => Err(field.reject(
                ::laravel::validation::Message::new("The :attribute is not a :carrier tracking number.")
                    .with("carrier", carrier.name()),
            )),
            _ => Ok(()),
        }
    }
}
