use std::path::PathBuf;

use laravel::config::Env;
use url::Url;

use crate::{LexwareOfficeException as Error, Result};

const DEFAULT_GATEWAY: &str = "https://api.lexware.io";
const MAX_INTEGER: u64 = 2_147_483_647;
const GATEWAY_ERROR: &str =
    "Expected an absolute HTTP gateway URL without credentials, query or fragment.";

/// Settings for outgoing requests and the optional webhook receiver.
#[derive(Clone)]
pub struct LexwareOfficeConfig {
    pub api_key: Option<String>,
    pub base_url: String,
    pub timeout: u64,
    pub cache_store: Option<String>,
    pub requests_per_second: u64,
    pub max_retries: u32,
    pub retry_delay_ms: u64,
    pub retry_writes: bool,
    pub webhook_enabled: bool,
    pub webhook_path: String,
    pub webhook_public_key_path: Option<PathBuf>,
    pub webhook_organization_id: Option<String>,
}

impl LexwareOfficeConfig {
    /// Read and validate the package settings from the application's environment.
    pub fn from_env(env: &Env) -> Result<Self> {
        let gateway = optional(env, "LEXWARE_OFFICE_BASE_URL");
        let url = gateway_url(gateway.as_deref().unwrap_or(DEFAULT_GATEWAY))?;
        let base_url = url.as_str().trim_end_matches('/').to_owned();
        Ok(Self {
            api_key: optional(env, "LEXWARE_OFFICE_API_KEY"),
            base_url,
            timeout: integer(env, "LEXWARE_OFFICE_TIMEOUT", 30, 1)?,
            cache_store: optional(env, "LEXWARE_OFFICE_CACHE_STORE"),
            requests_per_second: integer(env, "LEXWARE_OFFICE_REQUESTS_PER_SECOND", 2, 0)?,
            max_retries: integer(env, "LEXWARE_OFFICE_MAX_RETRIES", 3, 0)? as u32,
            retry_delay_ms: integer(env, "LEXWARE_OFFICE_RETRY_DELAY_MS", 500, 0)?,
            retry_writes: flag(env, "LEXWARE_OFFICE_RETRY_WRITES")?,
            webhook_enabled: flag(env, "LEXWARE_OFFICE_WEBHOOK_ENABLED")?,
            webhook_path: optional(env, "LEXWARE_OFFICE_WEBHOOK_PATH")
                .unwrap_or_else(|| "webhooks/lexware-office".to_owned()),
            webhook_public_key_path: optional(env, "LEXWARE_OFFICE_WEBHOOK_PUBLIC_KEY_PATH")
                .map(PathBuf::from),
            webhook_organization_id: optional(env, "LEXWARE_OFFICE_WEBHOOK_ORGANIZATION_ID"),
        })
    }

    pub(crate) fn gateway(&self) -> Result<Url> {
        for (key, value, min) in [
            ("LEXWARE_OFFICE_TIMEOUT", self.timeout, 1),
            (
                "LEXWARE_OFFICE_REQUESTS_PER_SECOND",
                self.requests_per_second,
                0,
            ),
            ("LEXWARE_OFFICE_MAX_RETRIES", u64::from(self.max_retries), 0),
            ("LEXWARE_OFFICE_RETRY_DELAY_MS", self.retry_delay_ms, 0),
        ] {
            if !(min..=MAX_INTEGER).contains(&value) {
                return Err(integer_error(key, min));
            }
        }
        gateway_url(&self.base_url)
    }
}

fn optional(env: &Env, key: &str) -> Option<String> {
    env.get::<String>(key)
        .filter(|value| !value.trim().is_empty())
}

fn flag(env: &Env, key: &str) -> Result<bool> {
    let Some(value) = optional(env, key) else {
        return Ok(false);
    };
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "on" | "yes" | "1" => Ok(true),
        "false" | "off" | "no" | "0" => Ok(false),
        _ => Err(Error::Configuration(format!("{key} must be a boolean."))),
    }
}

fn integer(env: &Env, key: &str, default: u64, min: u64) -> Result<u64> {
    let Some(value) = optional(env, key) else {
        return Ok(default);
    };
    let digits = value.trim();
    if digits.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(parsed) = digits.parse::<u64>()
        && (min..=MAX_INTEGER).contains(&parsed)
    {
        return Ok(parsed);
    }

    Err(integer_error(key, min))
}

fn integer_error(key: &str, min: u64) -> Error {
    Error::Configuration(format!(
        "{key} must be an integer between {min} and {MAX_INTEGER}."
    ))
}

fn gateway_url(value: &str) -> Result<Url> {
    let absolute = value.split_once("://").is_some_and(|(scheme, rest)| {
        let authority = rest.split('/').next().unwrap_or_default();
        matches!(scheme, "http" | "https") && !authority.is_empty() && !authority.contains('@')
    });
    Url::parse(value)
        .ok()
        .filter(|url| {
            absolute
                && !value.bytes().any(|byte| {
                    byte.is_ascii_whitespace() || byte.is_ascii_control() || byte == b'\\'
                })
                && url.has_host()
                && url.query().is_none()
                && url.fragment().is_none()
        })
        .ok_or_else(|| Error::Configuration(format!("LEXWARE_OFFICE_BASE_URL: {GATEWAY_ERROR}")))
}
