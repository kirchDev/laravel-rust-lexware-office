//! Events dispatched after successful webhook authentication.

use laravel::event;
use serde::{Deserialize, Serialize};

use crate::data::WebhookPayload;

/// Emitted for every verified delivery, including future event types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebhookReceived {
    pub payload: WebhookPayload,
}

// Keep the wire names, typed events and dispatch in one list so they cannot drift.
macro_rules! event_types {
    ($($name:ident => $wire:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
        pub enum EventType {
            $(#[serde(rename = $wire)] $name),+
        }

        impl EventType {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];

            pub fn as_str(self) -> &'static str {
                match self { $(Self::$name => $wire),+ }
            }

            pub fn from_wire(value: &str) -> Option<Self> {
                match value {
                    $($wire => Some(Self::$name),)+
                    _ => None,
                }
            }

            pub(crate) async fn dispatch(self, payload: WebhookPayload) -> laravel::Result<()> {
                match self { $(Self::$name => event::dispatch($name { payload }).await),+ }
            }
        }

        $(
            #[derive(Clone, Debug, PartialEq, Eq)]
            pub struct $name {
                pub payload: WebhookPayload,
            }
        )+
    };
}

event_types! {
    ArticleCreated => "article.created",
    ArticleChanged => "article.changed",
    ArticleDeleted => "article.deleted",
    ContactCreated => "contact.created",
    ContactChanged => "contact.changed",
    ContactDeleted => "contact.deleted",
    CreditNoteCreated => "credit-note.created",
    CreditNoteChanged => "credit-note.changed",
    CreditNoteDeleted => "credit-note.deleted",
    CreditNoteStatusChanged => "credit-note.status.changed",
    DeliveryNoteCreated => "delivery-note.created",
    DeliveryNoteChanged => "delivery-note.changed",
    DeliveryNoteDeleted => "delivery-note.deleted",
    DeliveryNoteStatusChanged => "delivery-note.status.changed",
    DownPaymentInvoiceCreated => "down-payment-invoice.created",
    DownPaymentInvoiceChanged => "down-payment-invoice.changed",
    DownPaymentInvoiceDeleted => "down-payment-invoice.deleted",
    DownPaymentInvoiceStatusChanged => "down-payment-invoice.status.changed",
    DunningCreated => "dunning.created",
    DunningChanged => "dunning.changed",
    DunningDeleted => "dunning.deleted",
    InvoiceCreated => "invoice.created",
    InvoiceChanged => "invoice.changed",
    InvoiceDeleted => "invoice.deleted",
    InvoiceStatusChanged => "invoice.status.changed",
    OrderConfirmationCreated => "order-confirmation.created",
    OrderConfirmationChanged => "order-confirmation.changed",
    OrderConfirmationDeleted => "order-confirmation.deleted",
    OrderConfirmationStatusChanged => "order-confirmation.status.changed",
    PaymentChanged => "payment.changed",
    QuotationCreated => "quotation.created",
    QuotationChanged => "quotation.changed",
    QuotationDeleted => "quotation.deleted",
    QuotationStatusChanged => "quotation.status.changed",
    RecurringTemplateCreated => "recurring-template.created",
    RecurringTemplateChanged => "recurring-template.changed",
    RecurringTemplateDeleted => "recurring-template.deleted",
    TokenRevoked => "token.revoked",
    VoucherCreated => "voucher.created",
    VoucherChanged => "voucher.changed",
    VoucherDeleted => "voucher.deleted",
    VoucherStatusChanged => "voucher.status.changed",
}
