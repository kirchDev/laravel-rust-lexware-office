#![allow(dead_code)]

use std::path::Path;

use laravel::foundation::{Application, ApplicationBuilder};
use laravel::http::client;
use laravel_lexware_office::{LexwareOfficeConfig, LexwareOfficeServiceProvider};
use serde_json::Value;

pub const ID: &str = "e9066f04-8cc7-4616-93f8-ac9ecc8479c8";
pub const BASE: &str = "https://lexware.example/v1";
pub const KEY: &str = "fixture-token";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(LexwareOfficeServiceProvider);
        })
        .with_envs([
            ("LEXWARE_OFFICE_BASE_URL", "https://lexware.example/v1/"),
            ("LEXWARE_OFFICE_API_KEY", KEY),
            ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", "0"),
            ("LEXWARE_OFFICE_RETRY_DELAY_MS", "0"),
        ])
}

pub fn create() -> Application {
    configure().create()
}

pub fn changing(change: impl FnOnce(&mut LexwareOfficeConfig) + 'static) -> ApplicationBuilder {
    configure().with_config(move |config, _| change(config.section_mut::<LexwareOfficeConfig>()))
}

pub fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

pub fn json(name: &str) -> Value {
    serde_json::from_str(&fixture(&format!("{name}.json"))).unwrap()
}

pub fn response(name: &str, status: u16) -> client::FakeResponse {
    client::response()
        .status(status)
        .body(fixture(&format!("{name}.json")))
}

pub fn fake(sequence: client::Sequence) -> client::HttpFake {
    client::fake()
        .with("https://lexware.example/v1/*", sequence)
        .prevent_stray_requests()
}
