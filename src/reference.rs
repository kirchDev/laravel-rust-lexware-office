//! Organization profile and reference lists.

use serde::{Deserialize, Serialize};

use crate::data::*;
use crate::enums::*;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Country {
    pub country_code: String,
    #[serde(rename = "countryNameEN")]
    pub country_name_en: String,
    #[serde(rename = "countryNameDE")]
    pub country_name_de: String,
    pub tax_classification: CountryTaxClassification,
}

impl Record for Country {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentCondition {
    pub id: String,
    pub organization_default: bool,
    pub payment_term_label_template: String,
    pub payment_term_duration: i64,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_discount_conditions: Option<PaymentDiscountConditions>,
}

impl Record for PaymentCondition {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PostingCategory {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: PostingCategoryType,
    pub contact_required: bool,
    pub split_allowed: bool,
    pub group_name: String,
}

impl Record for PostingCategory {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintLayout {
    pub id: String,
    pub name: String,
    pub default: bool,
}

impl Record for PrintLayout {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub organization_id: String,
    pub company_name: String,
    #[serde(deserialize_with = "object")]
    pub created: ProfileCreated,
    pub connection_id: String,
    pub tax_type: TaxType,
    pub small_business: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_features: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance_sales_principle: Option<DistanceSalesPrinciple>,
}

impl Record for Profile {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileCreated {
    pub user_id: String,
    pub user_name: String,
    pub user_email: String,
    pub date: String,
}

impl Record for ProfileCreated {}
