use serde::{Deserialize, Serialize};

use crate::data::*;
use crate::enums::{
    ElectronicDocumentProfile, ExecutionInterval, ExecutionStatus, ShippingType, VoucherStatus,
};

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
}

impl Record for CreditNote {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderConfirmation {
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_terms: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_conditions: Option<PaymentConditions>,
}

impl Record for OrderConfirmation {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryNote {
    pub voucher_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object_list")]
    pub line_items: Vec<LineItem>,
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
    pub related_vouchers: Option<Vec<RelatedVoucher>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_layout_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_terms: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub shipping_conditions: Option<ShippingConditions>,
}

impl Record for DeliveryNote {}

/// Lexware keeps every dunning a draft.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dunning {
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
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub shipping_conditions: Option<ShippingConditions>,
}

impl Record for Dunning {}

/// Read-only.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownPaymentInvoice {
    pub id: String,
    pub organization_id: String,
    pub created_date: String,
    pub updated_date: String,
    pub version: i64,
    pub voucher_status: VoucherStatus,
    pub voucher_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object_list")]
    pub line_items: Vec<LineItem>,
    #[serde(deserialize_with = "object")]
    pub total_price: TotalPrice,
    #[serde(deserialize_with = "object")]
    pub tax_conditions: TaxConditions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voucher_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub electronic_document_profile: Option<ElectronicDocumentProfile>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_amounts: Option<Vec<TaxAmount>>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_conditions: Option<PaymentConditions>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub shipping_conditions: Option<ShippingConditions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closing_invoice_id: Option<String>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub related_vouchers: Option<Vec<RelatedVoucher>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_layout_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

impl Record for DownPaymentInvoice {}

/// Read-only. A list omits the line items, tax data, version and language.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTemplate {
    pub id: String,
    pub organization_id: String,
    pub created_date: String,
    pub updated_date: String,
    #[serde(deserialize_with = "object")]
    pub address: Address,
    #[serde(deserialize_with = "object")]
    pub total_price: TotalPrice,
    #[serde(deserialize_with = "object")]
    pub recurring_template_settings: RecurringTemplateSettings,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub line_items: Option<Vec<LineItem>>,
    #[serde(
        default,
        deserialize_with = "optional_object_list",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_amounts: Option<Vec<TaxAmount>>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub tax_conditions: Option<TaxConditions>,
    #[serde(
        default,
        deserialize_with = "optional_object",
        skip_serializing_if = "Option::is_none"
    )]
    pub payment_conditions: Option<PaymentConditions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub introduction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

impl Record for RecurringTemplate {}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurringTemplateSettings {
    pub id: String,
    pub finalize: bool,
    pub shipping_type: ShippingType,
    pub execution_interval: ExecutionInterval,
    pub execution_status: ExecutionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retroactive_invoice: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_execution_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_execution_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_execution_failed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_execution_error_message: Option<String>,
}

impl Record for RecurringTemplateSettings {}
