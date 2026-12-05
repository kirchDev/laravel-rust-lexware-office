use serde::{Deserialize, Serialize};

use crate::data::*;
use crate::enums::{ElectronicDocumentProfile, VoucherStatus};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Invoice {
    pub voucher_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object_list")]
    pub line_items: Vec<LineItem>,
    #[serde(deserialize_with = "object")]
    pub total_price: TotalPrice,
    #[serde(deserialize_with = "object")]
    pub tax_conditions: TaxConditions,
    #[serde(deserialize_with = "object")]
    pub shipping_conditions: ShippingConditions,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(skip_serializing)]
    pub created_date: Option<String>,
    #[serde(skip_serializing)]
    pub updated_date: Option<String>,
    #[serde(skip_serializing)]
    pub version: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing)]
    pub archived: Option<bool>,
    #[serde(skip_serializing)]
    pub voucher_status: Option<VoucherStatus>,
    #[serde(skip_serializing)]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing)]
    pub electronic_document_profile: Option<ElectronicDocumentProfile>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub tax_amounts: Option<Vec<TaxAmount>>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub related_vouchers: Option<Vec<RelatedVoucher>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_layout_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(default, deserialize_with = "optional_object", skip_serializing)]
    pub files: Option<Document>,
    #[serde(skip_serializing)]
    pub due_date: Option<String>,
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
    pub payment_conditions: Option<PaymentConditions>,
    #[serde(skip_serializing)]
    pub closing_invoice: Option<bool>,
    #[serde(skip_serializing)]
    pub claimed_gross_amount: Option<Decimal>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub down_payment_deductions: Option<Vec<DownPaymentDeduction>>,
    #[serde(skip_serializing)]
    pub recurring_template_id: Option<String>,
}

impl Record for Invoice {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Quotation {
    pub voucher_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object_list")]
    pub line_items: Vec<LineItem>,
    #[serde(deserialize_with = "object")]
    pub total_price: TotalPrice,
    #[serde(deserialize_with = "object")]
    pub tax_conditions: TaxConditions,
    pub expiration_date: String,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(skip_serializing)]
    pub created_date: Option<String>,
    #[serde(skip_serializing)]
    pub updated_date: Option<String>,
    #[serde(skip_serializing)]
    pub version: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing)]
    pub archived: Option<bool>,
    #[serde(skip_serializing)]
    pub voucher_status: Option<VoucherStatus>,
    #[serde(skip_serializing)]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing)]
    pub electronic_document_profile: Option<ElectronicDocumentProfile>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub tax_amounts: Option<Vec<TaxAmount>>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub related_vouchers: Option<Vec<RelatedVoucher>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_layout_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(default, deserialize_with = "optional_object", skip_serializing)]
    pub files: Option<Document>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_conditions: Option<PaymentConditions>,
}

impl Record for Quotation {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditNote {
    pub voucher_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object_list")]
    pub line_items: Vec<LineItem>,
    #[serde(deserialize_with = "object")]
    pub total_price: TotalPrice,
    #[serde(deserialize_with = "object")]
    pub tax_conditions: TaxConditions,
    #[serde(skip_serializing)]
    pub id: Option<String>,
    #[serde(skip_serializing)]
    pub organization_id: Option<String>,
    #[serde(skip_serializing)]
    pub created_date: Option<String>,
    #[serde(skip_serializing)]
    pub updated_date: Option<String>,
    #[serde(skip_serializing)]
    pub version: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing)]
    pub archived: Option<bool>,
    #[serde(skip_serializing)]
    pub voucher_status: Option<VoucherStatus>,
    #[serde(skip_serializing)]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing)]
    pub electronic_document_profile: Option<ElectronicDocumentProfile>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub tax_amounts: Option<Vec<TaxAmount>>,
    #[serde(default, deserialize_with = "optional_object_list", skip_serializing)]
    pub related_vouchers: Option<Vec<RelatedVoucher>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_layout_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(default, deserialize_with = "optional_object", skip_serializing)]
    pub files: Option<Document>,
}

impl Record for CreditNote {}
