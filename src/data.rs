//! JSON records and binary download results.

use std::{fmt, marker::PhantomData};

use serde::de::{self, DeserializeOwned, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::value::RawValue;

pub use crate::decimal::{Decimal, InvalidDecimal};
use crate::enums::*;
pub use crate::vouchers::{CreditNote, Invoice, Quotation};

/// Read a record from a JSON object. Unknown fields are ignored.
pub trait Record: DeserializeOwned {
    fn from_json(json: impl AsRef<[u8]>) -> serde_json::Result<Self> {
        serde_json::from_slice::<Object<Self>>(json.as_ref()).map(|Object(record)| record)
    }
}

pub(crate) fn decode_object<T: Record>(raw: &RawValue) -> serde_json::Result<T> {
    T::from_json(raw.get())
}

// Serde structs can also deserialize from sequences. The wire records require JSON objects,
// so require a map while leaving the underlying deserializer in charge of depth and numbers.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<fn() -> T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object")
            }

            fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

pub(crate) fn object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    Object::deserialize(deserializer).map(|Object(record)| record)
}

pub(crate) fn optional_object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    Option::<Object<T>>::deserialize(deserializer).map(|value| value.map(|Object(record)| record))
}

pub(crate) fn object_list<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    Vec::<Object<T>>::deserialize(deserializer).map(unwrap_objects)
}

pub(crate) fn optional_object_list<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<Vec<T>>, D::Error> {
    Option::<Vec<Object<T>>>::deserialize(deserializer).map(|items| items.map(unwrap_objects))
}

fn unwrap_objects<T>(items: Vec<Object<T>>) -> Vec<T> {
    items.into_iter().map(|Object(record)| record).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub id: String,
    pub resource_uri: String,
    pub created_date: String,
    pub updated_date: String,
    pub version: i64,
}

impl Record for ActionResult {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub document_file_id: String,
}

impl Record for Document {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResult {
    pub id: String,
    pub voucher_id: String,
}

impl Record for UploadResult {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadedFile {
    pub contents: Vec<u8>,
    pub content_type: String,
    pub content_disposition: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventSubscription {
    pub subscription_id: String,
    pub organization_id: String,
    pub created_date: String,
    pub event_type: EventType,
    pub callback_url: String,
}

impl Record for EventSubscription {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionInput {
    pub event_type: EventType,
    #[serde(deserialize_with = "https_callback")]
    pub callback_url: String,
}

impl Record for SubscriptionInput {}

impl SubscriptionInput {
    pub fn new(event_type: EventType, callback_url: impl Into<String>) -> crate::Result<Self> {
        let input = Self {
            event_type,
            callback_url: callback_url.into(),
        };
        input.validate()?;
        Ok(input)
    }

    pub(crate) fn validate(&self) -> crate::Result<()> {
        validate_callback(&self.callback_url)
            .map_err(crate::LexwareOfficeException::InvalidArgument)
    }
}

fn https_callback<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let callback_url = String::deserialize(deserializer)?;
    validate_callback(&callback_url).map_err(de::Error::custom)?;
    Ok(callback_url)
}

fn validate_callback(value: &str) -> Result<(), &'static str> {
    let absolute = value.split_once("://").is_some_and(|(scheme, rest)| {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let host_and_port = authority.rsplit('@').next().unwrap_or_default();
        // The URL parser normalizes an empty explicit port away.
        scheme.eq_ignore_ascii_case("https")
            && !host_and_port.is_empty()
            && !host_and_port.ends_with(':')
    });
    if absolute
        && !value
            .bytes()
            .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control() || byte == b'\\')
        && url::Url::parse(value).is_ok_and(|url| url.has_host() && url.port() != Some(0))
    {
        return Ok(());
    }
    Err("A subscription callback requires an absolute HTTPS URL with a valid port.")
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookPayload {
    pub organization_id: String,
    pub event_type: String,
    pub resource_id: String,
    pub event_date: String,
}

impl Record for WebhookPayload {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    #[serde(deserialize_with = "object")]
    pub roles: ContactRoles,
    pub version: i64,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub company: Option<Company>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub person: Option<Person>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub addresses: Option<ContactAddresses>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub x_rechnung: Option<XRechnung>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub email_addresses: Option<EmailAddresses>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub phone_numbers: Option<PhoneNumbers>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing)]
    pub archived: Option<bool>,
}

impl Record for Contact {}

impl Contact {
    pub fn new(roles: ContactRoles, version: i64) -> Self {
        Self {
            roles,
            version,
            id: None,
            organization_id: None,
            company: None,
            person: None,
            addresses: None,
            x_rechnung: None,
            email_addresses: None,
            phone_numbers: None,
            note: None,
            archived: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactRoles {
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub customer: Option<ContactRole>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub vendor: Option<ContactRole>,
}

impl Record for ContactRoles {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactRole {
    pub number: Option<i64>,
}

impl Record for ContactRole {}

impl Serialize for ContactRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        serializer.serialize_map(Some(0))?.end()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub last_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salutation: Option<String>,
}

impl Record for Person {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Company {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vat_registration_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_tax_free_invoices: Option<bool>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub contact_persons: Option<Vec<ContactPerson>>,
}

impl Record for Company {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContactPerson {
    pub last_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub salutation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
}

impl Record for ContactPerson {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ContactAddresses {
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub billing: Option<Vec<Address>>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub shipping: Option<Vec<Address>>,
}

impl Record for ContactAddresses {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supplement: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
    #[serde(skip_serializing)]
    pub contact_person: Option<String>,
}

impl Record for Address {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XRechnung {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buyer_reference: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vendor_number_at_customer: Option<String>,
}

impl Record for XRechnung {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct EmailAddresses {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub office: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<Vec<String>>,
}

impl Record for EmailAddresses {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct PhoneNumbers {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub office: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fax: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<Vec<String>>,
}

impl Record for PhoneNumbers {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Article {
    pub title: String,
    #[serde(rename = "type")]
    pub r#type: ArticleType,
    pub unit_name: String,
    #[serde(deserialize_with = "object")]
    pub price: ArticlePrice,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(skip_serializing)]
    pub created_date: Option<String>,
    #[serde(skip_serializing)]
    pub updated_date: Option<String>,
    #[serde(skip_serializing)]
    pub archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub article_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gtin: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Record for Article {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArticlePrice {
    pub leading_price: LeadingPrice,
    pub tax_rate: Decimal,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_price: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_price: Option<Decimal>,
}

impl Record for ArticlePrice {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineItem {
    #[serde(rename = "type")]
    pub r#type: LineItemType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit_name: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub unit_price: Option<UnitPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_percentage: Option<Decimal>,
    #[serde(skip_serializing)]
    pub line_item_amount: Option<Decimal>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub sub_items: Option<Vec<LineItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alternative: Option<bool>,
}

impl Record for LineItem {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitPrice {
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub net_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gross_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_rate_percentage: Option<Decimal>,
}

impl Record for UnitPrice {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotalPrice {
    pub currency: String,
    #[serde(skip_serializing)]
    pub total_net_amount: Option<Decimal>,
    #[serde(skip_serializing)]
    pub total_gross_amount: Option<Decimal>,
    #[serde(skip_serializing)]
    pub total_tax_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_discount_absolute: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_discount_percentage: Option<Decimal>,
}

impl Record for TotalPrice {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxConditions {
    pub tax_type: TaxType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_sub_type: Option<TaxSubType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_type_note: Option<String>,
}

impl Record for TaxConditions {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentConditions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_term_label: Option<String>,
    #[serde(skip_serializing)]
    pub payment_term_label_template: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_term_duration: Option<i64>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_discount_conditions: Option<PaymentDiscountConditions>,
}

impl Record for PaymentConditions {}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentDiscountConditions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_percentage: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub discount_range: Option<i64>,
}

impl Record for PaymentDiscountConditions {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShippingConditions {
    pub shipping_type: ShippingType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_end_date: Option<String>,
}

impl Record for ShippingConditions {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxAmount {
    pub tax_rate_percentage: Decimal,
    pub tax_amount: Decimal,
    pub net_amount: Decimal,
}

impl Record for TaxAmount {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownPaymentDeduction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_gross_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_net_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub received_tax_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax_rate_percentage: Option<Decimal>,
}

impl Record for DownPaymentDeduction {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedVoucher {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_type: Option<String>,
}

impl Record for RelatedVoucher {}
