<div align="center">

# 📦 laravel-rust-lexware-office

**Lexware Office (formerly lexoffice) API client for Laravel for Rust: typed resources, rate limiting, retries, and verified webhooks.**

[![Latest Version on crates.io](https://img.shields.io/crates/v/laravel-rust-lexware-office.svg?style=flat-square&color=4f46e5)](https://crates.io/crates/laravel-rust-lexware-office)
[![Total Downloads](https://img.shields.io/crates/d/laravel-rust-lexware-office.svg?style=flat-square&color=4f46e5)](https://crates.io/crates/laravel-rust-lexware-office)
[![Tests](https://img.shields.io/github/actions/workflow/status/kirchDev/laravel-rust-lexware-office/ci.yml?branch=main&style=flat-square&label=tests)](https://github.com/kirchDev/laravel-rust-lexware-office/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/laravel-rust-lexware-office.svg?style=flat-square&color=10b981)](LICENSE)

</div>

---

```rust
use laravel_lexware_office::Client;

let client = Client::resolve().await?;
let invoice = client.invoices().get(invoice_id).await?;
```

Read the exact invoice total from `invoice.total_price.total_gross_amount` as a `Decimal`.

## 📦 Installation

Requires Rust 1.99 or later, Laravel for Rust 0.7 and OpenSSL development libraries.

```bash
cargo add laravel-rust-lexware-office
```

Register the provider in your application builder.

```rust
use laravel::Application;
use laravel_lexware_office::LexwareOfficeServiceProvider;

let application = Application::configure().with_providers(|providers| {
    providers.add(LexwareOfficeServiceProvider);
});
```

Set `LEXWARE_OFFICE_API_KEY` to the API key for your organization. [Create a Lexware API key](https://app.lexware.de/addons/public-api)

## 🚀 Quick start

Create a customer, then retrieve the contact by the ID in the action result. In a handler, Laravel for Rust can inject the same client as `Inject<Client>`.

```rust
use laravel_lexware_office::{
    Client,
    data::{Contact, ContactRole, ContactRoles, Person},
};

let client = Client::resolve().await?;
let contacts = client.contacts();
let mut customer = Contact::new(
    ContactRoles { customer: Some(ContactRole::default()), vendor: None },
    0,
);
customer.person = Some(Person {
    last_name: "Musterfrau".into(),
    first_name: Some("Inge".into()),
    salutation: None,
});

let result = contacts.create(&customer).await?;
let customer = contacts.get(&result.id).await?;
```

Build a lazy contacts query with `contacts.list(ContactFilters::default())?` and iterate its `stream()`. Each new stream starts at page zero. [Resource API](https://docs.rs/laravel-rust-lexware-office/latest/laravel_lexware_office/resources/index.html)

## ✨ Features

- **🧾 Sales documents** — Create draft or finalized invoices, quotations, order confirmations, delivery notes and credit notes, and dunnings for an invoice. Read down payment invoices and recurring templates. Download the PDF or supported e-invoice representation. [Document guide](docs/1.guides/2.download-documents.md)
- **📚 Bookkeeping** — Create and update vouchers, attach receipts, search the voucherlist and read payments. [Bookkeeping guide](docs/1.guides/3.bookkeeping.md)
- **🗂️ Reference data** — Read the profile, countries, posting categories, payment conditions and print layouts.
- **📎 Files** — Upload voucher bytes as multipart data. Read the file ID and voucher ID from the accepted upload.
- **🔢 Exact decimals** — Use `Decimal::new("19.9900")?` for amounts, tax rates and quantities. The client writes JSON numbers and preserves their precision when reading.
- **⏱️ Shared rate limiting** — Workers sharing a cache coordinate requests per API key. The client handles throttling and temporary server failures. [Retry rules](https://github.com/kirchDev/laravel-lexware-office/blob/main/CONVENTIONS.md#transport-and-errors)
- **📡 Webhooks** — Register subscriptions and listen for signed events such as `InvoiceStatusChanged`. [Webhook setup](docs/1.guides/1.receive-webhooks.md)

## ⚙️ Configuration

The default gateway is `https://api.lexware.io`. Set `LEXWARE_OFFICE_CACHE_STORE` to a stateful shared cache with atomic add and increment. Workers using the same API key need the same cache namespace, clock and rate. Pacing counts attempts in one-second windows, so a burst across a boundary can reach twice the configured rate. `LEXWARE_OFFICE_TIMEOUT` applies separately to pacing admission and the subsequent HTTP attempt. The application enables the framework feature for its chosen driver. Override settings with `with_config` and `config.section_mut::<LexwareOfficeConfig>()`. [Environment variables and defaults](src/config.rs)

The pacer checks its deadline before each cache operation. If the counter expires or the wall-clock second changes during admission, it retries in the current window within the original deadline. Atomic increment preserves the counter’s two-second expiry and leaves an expired key absent. Pacing checks the resolved cache store, including runtime replacements registered with `add_store`.

Laravel for Rust treats the environment literals `null`, `(null)`, `empty` and `(empty)` as unset, so the package applies the setting’s default.

## 🤝 Contributing

Target `dev` and run the full gate locally. HTTP tests use Laravel for Rust's fake, shared API fixtures and the official signed webhook example. [Development setup](CONTRIBUTING.md)

## 🛣️ Versioning

Releases follow [Semantic Versioning](https://semver.org/) through [bumpthis](https://github.com/kirchDev/bumpthis). [Changelog](CHANGELOG.md)

## 📄 License

[MIT](LICENSE) © [Titus Kirch](https://github.com/TitusKirch/) / [IT-Dienstleistungen Titus Kirch](https://kirch.dev)
