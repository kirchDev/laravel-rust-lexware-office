//! Enumerations with Lexware Office wire spellings.

use serde::{Deserialize, Serialize};

pub use crate::events::EventType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ArticleType {
    Product,
    Service,
}

impl ArticleType {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Product => "PRODUCT",
            Self::Service => "SERVICE",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LeadingPrice {
    Net,
    Gross,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LineItemType {
    Service,
    Material,
    Custom,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaxType {
    Net,
    Gross,
    #[serde(rename = "vatfree")]
    VatFree,
    IntraCommunitySupply,
    ConstructionService13b,
    ExternalService13b,
    ThirdPartyCountryService,
    ThirdPartyCountryDelivery,
    PhotovoltaicEquipment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TaxSubType {
    DistanceSales,
    ElectronicServices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ShippingType {
    Service,
    ServicePeriod,
    Delivery,
    DeliveryPeriod,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum VoucherStatus {
    Draft,
    Open,
    Paid,
    PaidOff,
    Voided,
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum ElectronicDocumentProfile {
    #[serde(rename = "NONE")]
    None,
    #[serde(rename = "EN16931")]
    En16931,
    XRechnung,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum MediaType {
    #[default]
    #[serde(rename = "*/*")]
    Any,
    #[serde(rename = "application/pdf")]
    Pdf,
    #[serde(rename = "application/xml")]
    Xml,
    #[serde(rename = "image/jpeg")]
    Jpeg,
    #[serde(rename = "image/png")]
    Png,
}

impl MediaType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Any => "*/*",
            Self::Pdf => "application/pdf",
            Self::Xml => "application/xml",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }
}
