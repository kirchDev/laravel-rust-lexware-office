//! JSON values of an upstream error, which keep every number exactly as it was sent.

use std::collections::BTreeMap;
use std::ops::{Deref, Index};

use serde::{Serialize, Serializer};
use serde_json::{Map, Number, Value};

use crate::data::Decimal;

/// One JSON value of an upstream error. Unlike `serde_json::Value`, its numbers keep their spelling.
#[derive(Clone, Debug, PartialEq)]
pub enum ErrorValue {
    Null,
    Bool(bool),
    Number(Decimal),
    String(String),
    Array(Vec<ErrorValue>),
    Object(ErrorObject),
}

impl ErrorValue {
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    pub fn is_array(&self) -> bool {
        matches!(self, Self::Array(_))
    }

    pub fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_number(&self) -> Option<&Decimal> {
        match self {
            Self::Number(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&Vec<ErrorValue>> {
        match self {
            Self::Array(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&ErrorObject> {
        match self {
            Self::Object(value) => Some(value),
            _ => None,
        }
    }

    /// The field of an object, or `None` for a missing field and for every other value.
    pub fn get(&self, key: &str) -> Option<&ErrorValue> {
        self.as_object()?.get(key)
    }
}

/// Like `serde_json::Value`, a missing field reads as null.
impl Index<&str> for ErrorValue {
    type Output = ErrorValue;

    fn index(&self, key: &str) -> &ErrorValue {
        self.get(key).unwrap_or(&ErrorValue::Null)
    }
}

impl PartialEq<str> for ErrorValue {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == Some(other)
    }
}

impl PartialEq<&str> for ErrorValue {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

/// Compares numbers the way `serde_json` reads them, so only the spelling may differ.
impl PartialEq<Value> for ErrorValue {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Self::Null, Value::Null) => true,
            (Self::Bool(a), Value::Bool(b)) => a == b,
            (Self::Number(a), Value::Number(b)) => {
                a.as_str().parse::<Number>().is_ok_and(|a| a == *b)
            }
            (Self::String(a), Value::String(b)) => a == b,
            (Self::Array(a), Value::Array(b)) => a == b,
            (Self::Object(a), Value::Object(b)) => a == b,
            _ => false,
        }
    }
}

impl Serialize for ErrorValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Bool(value) => serializer.serialize_bool(*value),
            Self::Number(value) => value.serialize(serializer),
            Self::String(value) => serializer.serialize_str(value),
            Self::Array(value) => value.serialize(serializer),
            Self::Object(value) => value.serialize(serializer),
        }
    }
}

/// The fields of an upstream error object.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct ErrorObject(pub(crate) BTreeMap<String, ErrorValue>);

impl ErrorObject {
    pub(crate) const EMPTY: &'static Self = &Self(BTreeMap::new());
}

impl Deref for ErrorObject {
    type Target = BTreeMap<String, ErrorValue>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl PartialEq<Map<String, Value>> for ErrorObject {
    fn eq(&self, other: &Map<String, Value>) -> bool {
        self.len() == other.len()
            && self
                .iter()
                .all(|(key, value)| other.get(key).is_some_and(|other| value == other))
    }
}
