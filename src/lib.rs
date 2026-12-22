//! Lexware Office (formerly lexoffice) API client for Laravel for Rust: typed resources, rate limiting, retries, and verified webhooks.

mod config;
pub mod data;
mod decimal;
pub mod enums;
pub mod error;
mod error_value;
pub mod events;
mod pacer;
mod provider;
pub mod resources;
mod transport;
mod vouchers;
mod webhooks;

pub use config::LexwareOfficeConfig;
pub use error::{LexwareOfficeException, Result};
pub use provider::LexwareOfficeServiceProvider;

use laravel::container::{self, Inject};

use crate::resources::{
    Articles, Contacts, CreditNotes, EventSubscriptions, Files, Invoices, Quotations, SalesVouchers,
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

    pub fn files(&self) -> Files<'_> {
        Files(&self.transport)
    }

    pub fn event_subscriptions(&self) -> EventSubscriptions<'_> {
        EventSubscriptions(&self.transport)
    }
}
