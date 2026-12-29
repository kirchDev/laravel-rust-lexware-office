use std::{fmt, str::FromStr};

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use serde_json::value::RawValue;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("Expected an exact JSON number.")]
pub struct InvalidDecimal;

/// A validated JSON number lexeme, retaining precision, scale and exponent spelling.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Decimal(String);

impl Decimal {
    pub fn new(value: impl Into<String>) -> Result<Self, InvalidDecimal> {
        let value = value.into();
        let raw: &RawValue = serde_json::from_str(&value).map_err(|_| InvalidDecimal)?;
        if raw.get() == value
            && value.starts_with(['-', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9'])
        {
            Ok(Self(value))
        } else {
            Err(InvalidDecimal)
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Decimal {
    type Err = InvalidDecimal;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for Decimal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        RawValue::from_string(self.0.clone())
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Box::<RawValue>::deserialize(deserializer)?;
        Self::new(raw.get()).map_err(de::Error::custom)
    }
}

/// Reads a decimal that Lexware may quote. Every other decimal requires a JSON number.
pub(crate) fn quoted_decimal<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Decimal, D::Error> {
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    let quoted = serde_json::from_str::<String>(raw.get());
    Decimal::new(quoted.as_deref().unwrap_or(raw.get())).map_err(de::Error::custom)
}
