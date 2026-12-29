//! Lexware Office (formerly lexoffice) API client for Laravel for Rust: typed resources, rate limiting, retries, and verified webhooks.

mod bookkeeping;
mod config;
pub mod data;
mod decimal;
pub mod enums;
pub mod error;
mod error_value;
pub mod events;
mod pacer;
mod provider;
mod reference;
pub mod resources;
mod transport;
mod vouchers;
mod webhooks;

pub use config::LexwareOfficeConfig;
pub use error::{LexwareOfficeException, Result};
pub use provider::LexwareOfficeServiceProvider;

use laravel::container::{self, Inject};

use crate::resources::{
    Articles, Contacts, Countries, CreditNotes, DeliveryNotes, DownPaymentInvoices, Dunnings,
    EventSubscriptions, Files, Invoices, OrderConfirmations, PaymentConditions, Payments,
    PostingCategories, PrintLayouts, Profiles, Quotations, RecurringTemplates, ReferenceList,
    SalesVouchers, Voucherlist, Vouchers,
};
use crate::transport::Transport;

/// The client resolved by the service provider or injected into a handler with `Inject<Client>`.
#[derive(Clone)]
pub struct Client {
    transport: Transport,
}

impl Client {
    /// Build a client with explicit settings. Operations run within an application context.
    pub fn new(config: LexwareOfficeConfig) -> Self {
        Self {
            transport: Transport::new(config),
        }
    }

    /// Resolve the singleton registered by the package.
    pub async fn resolve() -> laravel::Result<Inject<Self>> {
        container::resolve().await
    }

    pub fn contacts(&self) -> Contacts<'_> {
        Contacts(&self.transport)
    }

    pub fn articles(&self) -> Articles<'_> {
        Articles(&self.transport)
    }

    pub fn invoices(&self) -> Invoices<'_> {
        SalesVouchers::new(&self.transport, "invoices")
    }

    pub fn quotations(&self) -> Quotations<'_> {
        SalesVouchers::new(&self.transport, "quotations")
    }

    pub fn credit_notes(&self) -> CreditNotes<'_> {
        SalesVouchers::new(&self.transport, "credit-notes")
    }

    pub fn order_confirmations(&self) -> OrderConfirmations<'_> {
        SalesVouchers::new(&self.transport, "order-confirmations")
    }

    pub fn delivery_notes(&self) -> DeliveryNotes<'_> {
        SalesVouchers::new(&self.transport, "delivery-notes")
    }

    pub fn down_payment_invoices(&self) -> DownPaymentInvoices<'_> {
        SalesVouchers::new(&self.transport, "down-payment-invoices")
    }

    pub fn dunnings(&self) -> Dunnings<'_> {
        SalesVouchers::new(&self.transport, "dunnings")
    }

    pub fn recurring_templates(&self) -> RecurringTemplates<'_> {
        RecurringTemplates(&self.transport)
    }

    pub fn voucherlist(&self) -> Voucherlist<'_> {
        Voucherlist(&self.transport)
    }

    pub fn vouchers(&self) -> Vouchers<'_> {
        Vouchers(&self.transport)
    }

    pub fn payments(&self) -> Payments<'_> {
        Payments(&self.transport)
    }

    pub fn profile(&self) -> Profiles<'_> {
        Profiles(&self.transport)
    }

    pub fn countries(&self) -> Countries<'_> {
        ReferenceList::new(&self.transport, "countries")
    }

    pub fn payment_conditions(&self) -> PaymentConditions<'_> {
        ReferenceList::new(&self.transport, "payment-conditions")
    }

    pub fn posting_categories(&self) -> PostingCategories<'_> {
        ReferenceList::new(&self.transport, "posting-categories")
    }

    pub fn print_layouts(&self) -> PrintLayouts<'_> {
        ReferenceList::new(&self.transport, "print-layouts")
    }

    pub fn files(&self) -> Files<'_> {
        Files(&self.transport)
    }

    pub fn event_subscriptions(&self) -> EventSubscriptions<'_> {
        EventSubscriptions(&self.transport)
    }
}
