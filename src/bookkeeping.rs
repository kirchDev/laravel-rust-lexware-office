//! Bookkeeping vouchers, the voucherlist and payments.

use serde::{Deserialize, Serialize};

use crate::data::*;
use crate::decimal::quoted_decimal;
use crate::enums::*;

/// A bookkeeping voucher. Write dates as `yyyy-MM-dd`. A read returns date-times.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voucher {
    #[serde(rename = "type")]
    pub r#type: VoucherType,
    pub tax_type: TaxType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_status: Option<VoucherStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shipping_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_gross_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_tax_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_collective_contact: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub voucher_items: Option<Vec<VoucherItem>>,
    /// Lexware permanently deletes files missing from an update.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<String>>,
    #[serde(skip_serializing)]
    pub created_date: Option<String>,
    #[serde(skip_serializing)]
    pub updated_date: Option<String>,
}

impl Record for Voucher {}

impl Voucher {
    pub fn new(r#type: VoucherType, tax_type: TaxType) -> Self {
        Self {
            r#type,
            tax_type,
            version: None,
            id: None,
            organization_id: None,
            voucher_status: None,
            voucher_number: None,
            voucher_date: None,
            shipping_date: None,
            due_date: None,
            total_gross_amount: None,
            total_tax_amount: None,
            use_collective_contact: None,
            contact_name: None,
            contact_id: None,
            remark: None,
            voucher_items: None,
            files: None,
            created_date: None,
            updated_date: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoucherItem {
    pub amount: Decimal,
    pub tax_amount: Decimal,
    pub tax_rate_percent: Decimal,
    pub category_id: String,
}

impl Record for VoucherItem {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoucherFile {
    pub id: String,
}

impl Record for VoucherFile {}

/// Type and status stay strings because Lexware announces new values.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoucherlistEntry {
    pub id: String,
    pub voucher_type: String,
    pub voucher_status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_amount: Option<Decimal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

impl Record for VoucherlistEntry {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    /// Lexware documents a number and also returns a quoted number.
    #[serde(deserialize_with = "quoted_decimal")]
    pub open_amount: Decimal,
    pub currency: String,
    pub payment_status: PaymentStatus,
    pub voucher_type: VoucherType,
    pub voucher_status: VoucherStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_date: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_items: Option<Vec<PaymentItem>>,
}

impl Record for Payment {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentItem {
    pub payment_item_type: PaymentItemType,
    pub posting_date: String,
    pub amount: Decimal,
    pub currency: String,
}

impl Record for PaymentItem {}
