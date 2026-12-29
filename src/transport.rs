use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use futures_util::TryStreamExt;
use laravel::axum::body::Bytes;
use laravel::http::{Method, client};
use serde::Serialize;
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};

use crate::data::{DownloadedFile, Record, decode_list};
use crate::enums::MediaType;
use crate::error::{ErrorObject, ErrorValue, HttpFailure, LexwareOfficeException as Error, Result};
use crate::{LexwareOfficeConfig, pacer};

pub(crate) type Query = Vec<(&'static str, String)>;

#[derive(Clone)]
pub(crate) struct Transport {
    config: Arc<LexwareOfficeConfig>,
    gateway: std::result::Result<String, String>,
    http: client::Client,
}

impl Transport {
    pub(crate) fn new(config: LexwareOfficeConfig) -> Self {
        let gateway = config
            .gateway()
            .map(|mut url| {
                let base = url.path().trim_end_matches('/');
                let root = base.strip_suffix("/v1").unwrap_or(base);
                url.set_path(&format!("{root}/v1/"));
                String::from(url)
            })
            .map_err(|error| error.to_string());
        Self {
            config: Arc::new(config),
            gateway,
            http: client::Client::for_provider(),
        }
    }

    pub(crate) async fn get<T: Record>(&self, path: &str, query: &Query) -> Result<T> {
        decode(
            &self
                .request(Method::GET, path, query, None, "application/json")
                .await?,
        )
    }

    pub(crate) async fn get_with_status<T: Record>(
        &self,
        path: &str,
        query: &Query,
    ) -> Result<(u16, T)> {
        let response = self
            .request(Method::GET, path, query, None, "application/json")
            .await?;
        Ok((response.status().as_u16(), decode(&response)?))
    }

    pub(crate) async fn list<T: Record>(&self, path: &str) -> Result<Vec<T>> {
        let response = self
            .request(Method::GET, path, &Query::new(), None, "application/json")
            .await?;
        decode_list(response.bytes())
            .map_err(|source| malformed(response.status().as_u16(), source))
    }

    pub(crate) async fn write<T: Record>(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        data: &impl Serialize,
    ) -> Result<T> {
        let body = serde_json::to_vec(data).map_err(Error::Encode)?;
        let payload = Some((Bytes::from(body), "application/json"));
        decode(
            &self
                .request(method, path, query, payload, "application/json")
                .await?,
        )
    }

    pub(crate) async fn delete(&self, path: &str) -> Result<()> {
        self.request(
            Method::DELETE,
            path,
            &Query::new(),
            None,
            "application/json",
        )
        .await?;
        Ok(())
    }

    pub(crate) async fn download(&self, path: &str, accept: MediaType) -> Result<DownloadedFile> {
        let response = self
            .request(Method::GET, path, &Query::new(), None, accept.as_str())
            .await?;
        Ok(DownloadedFile {
            contents: response.bytes().to_vec(),
            content_type: response_header(&response, "Content-Type"),
            content_disposition: response_header(&response, "Content-Disposition"),
        })
    }

    pub(crate) async fn upload<T: Record>(
        &self,
        path: &str,
        filename: &str,
        contents: &[u8],
        fields: &[(&'static str, &'static str)],
    ) -> Result<T> {
        use client::reqwest::multipart::{Form, Part};

        if filename.contains(char::is_control) {
            return Err(Error::InvalidArgument(
                "Upload filenames cannot contain control characters.",
            ));
        }
        let filename = filename
            .rsplit(['/', '\\'])
            .find(|part| !part.is_empty())
            .unwrap_or_default();
        let extension = filename
            .rsplit_once('.')
            .map_or("", |(_, extension)| extension);
        let media_type = match extension.to_ascii_lowercase().as_str() {
            "pdf" => MediaType::Pdf.as_str(),
            "jpg" | "jpeg" => MediaType::Jpeg.as_str(),
            "png" => MediaType::Png.as_str(),
            "xml" => MediaType::Xml.as_str(),
            _ => "application/octet-stream",
        };
        let file = Part::bytes(contents.to_vec())
            .file_name(filename.to_owned())
            .mime_str(media_type)
            .map_err(Error::Multipart)?;

        // Encode once so retries send the same bytes and multipart boundary.
        let form = fields
            .iter()
            .fold(Form::new().part("file", file), |form, &(name, value)| {
                form.text(name, value)
            });
        let content_type = format!("multipart/form-data; boundary={}", form.boundary());
        let body: Vec<Bytes> = form
            .into_stream()
            .try_collect()
            .await
            .map_err(Error::Multipart)?;
        let bytes = body.concat();
        let payload = Some((Bytes::from(bytes), content_type.as_str()));
        decode(
            &self
                .request(
                    Method::POST,
                    path,
                    &Query::new(),
                    payload,
                    "application/json",
                )
                .await?,
        )
    }

    async fn request(
        &self,
        method: Method,
        path: &str,
        query: &Query,
        payload: Option<(Bytes, &str)>,
        accept: &str,
    ) -> Result<client::Response> {
        let cfg = &self.config;
        let token = cfg
            .api_key
            .as_deref()
            .filter(|key| !key.trim().is_empty())
            .ok_or_else(|| {
                Error::Unauthorized(HttpFailure {
                    status: None,
                    message: "Configure LEXWARE_OFFICE_API_KEY.".to_owned(),
                    error: Default::default(),
                })
            })?;
        let gateway = self
            .gateway
            .as_ref()
            .map_err(|message| Error::Configuration(message.clone()))?;
        let url = format!("{gateway}{path}");

        let digest: String = Sha256::digest(token)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let pace_key = format!("lexware-office:rate:{digest}");
        let attempt_timeout = Duration::from_secs(cfg.timeout);
        let store = cfg
            .cache_store
            .as_deref()
            .filter(|name| !name.trim().is_empty());
        let mut attempt = 0;
        loop {
            pacer::acquire(&pace_key, store, cfg.requests_per_second, attempt_timeout).await?;

            let mut request = self
                .http
                .request(method.clone(), url.as_str())
                .token(token)
                .accept(accept)
                .query(query)
                .timeout(attempt_timeout);
            if let Some((bytes, content_type)) = &payload {
                request = request.body(bytes.clone(), content_type);
            }

            let response = request.await.map_err(|error| match error {
                client::Error::Connection(cause) => Error::Connection(cause),
                other => Error::Request(other),
            })?;
            if response.successful() {
                return Ok(response);
            }

            let retry = response.status().as_u16() == 429
                || (response.server_error() && (method == Method::GET || cfg.retry_writes));
            if !retry || attempt >= cfg.max_retries {
                return Err(failure(&response));
            }

            let delay = backoff(cfg.retry_delay_ms, attempt);
            let retry_after = retry_after(
                response.header("Retry-After").unwrap_or(""),
                laravel::now().timestamp().as_second(),
            );
            tokio::time::sleep(delay.max(retry_after)).await;
            attempt += 1;
        }
    }
}

fn response_header(response: &client::Response, name: &str) -> String {
    response
        .headers()
        .get(name)
        .map_or_else(String::new, |header| {
            let bytes = header.as_bytes();
            match std::str::from_utf8(bytes) {
                Ok(text) => text.to_owned(),
                Err(_) => bytes.iter().copied().map(char::from).collect(),
            }
        })
}

pub(crate) fn malformed(status: u16, source: serde_json::Error) -> Error {
    Error::MalformedResponse { status, source }
}

fn decode<T: Record>(response: &client::Response) -> Result<T> {
    T::from_json(response.bytes()).map_err(|source| malformed(response.status().as_u16(), source))
}

fn failure(response: &client::Response) -> Error {
    let status = response.status().as_u16();
    let error = serde_json::from_slice::<BTreeMap<String, &RawValue>>(response.bytes())
        .and_then(|fields| decode_error_fields(fields, 0))
        .unwrap_or_default();
    let message = error
        .get("message")
        .and_then(ErrorValue::as_str)
        .map_or_else(|| format!("Lexware Office HTTP {status}"), str::to_owned);
    let failure = HttpFailure {
        status: Some(status),
        message,
        error,
    };
    match status {
        400 | 406 | 422 => Error::Validation(failure),
        401 | 403 => Error::Unauthorized(failure),
        404 => Error::NotFound(failure),
        409 => Error::Conflict(failure),
        429 => Error::RateLimited(failure),
        500..=599 => Error::Server(failure),
        _ => Error::Unexpected(failure),
    }
}

fn backoff(base: u64, index: u32) -> Duration {
    Duration::from_millis(base.saturating_mul(1 << index.min(15)).min(30_000))
}

fn retry_after(value: &str, now: i64) -> Duration {
    const MAX_SECONDS: u64 = 2_147_483;
    let value = value.trim_matches([' ', '\t']);
    if !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Duration::from_secs(value.parse::<u64>().unwrap_or(MAX_SECONDS).min(MAX_SECONDS));
    }

    let seconds = httpdate::parse_http_date(value)
        .ok()
        .filter(|date| httpdate::fmt_http_date(*date) == value)
        .and_then(|date| date.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |date| {
            let at = date.as_secs() as i64;
            u64::try_from(at.saturating_sub(now)).unwrap_or_default()
        });
    Duration::from_secs(seconds.min(MAX_SECONDS))
}

fn decode_error_fields(
    fields: BTreeMap<String, &RawValue>,
    depth: usize,
) -> serde_json::Result<ErrorObject> {
    fields
        .into_iter()
        .map(|(key, raw)| Ok((key, decode_error_value(raw, depth + 1)?)))
        .collect::<serde_json::Result<_>>()
        .map(ErrorObject)
}

fn decode_error_value(raw: &RawValue, depth: usize) -> serde_json::Result<ErrorValue> {
    if depth >= 128 {
        return Err(serde::de::Error::custom(
            "Error object exceeds maximum JSON depth.",
        ));
    }
    let text = raw.get();
    match text.as_bytes().first() {
        Some(b'{') => {
            decode_error_fields(serde_json::from_str(text)?, depth).map(ErrorValue::Object)
        }
        Some(b'[') => serde_json::from_str::<Vec<&RawValue>>(text)?
            .into_iter()
            .map(|item| decode_error_value(item, depth + 1))
            .collect::<serde_json::Result<Vec<_>>>()
            .map(ErrorValue::Array),
        Some(b'"') => serde_json::from_str(text).map(ErrorValue::String),
        Some(b't' | b'f') => serde_json::from_str(text).map(ErrorValue::Bool),
        Some(b'n') => Ok(ErrorValue::Null),
        _ => serde_json::from_str(text).map(ErrorValue::Number),
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, retry_after};

    #[test]
    fn saturates_retry_after_and_accepts_only_unsigned_seconds_or_exact_imf_fixdate() {
        let now = 1_893_456_000; // 2030-01-01 00:00:00 UTC
        for invalid in [
            "next Thursday",
            "+3",
            "-1",
            "1.5",
            "Wed, 01 Jan 2030 00:00:08 GMT",
            "Thu, 31 Feb 2030 00:00:08 GMT",
            "Tue, 01 Jan 2030 00:00:08 PST",
            "Tuesday, 01-Jan-30 00:00:08 GMT",
            "Tue Jan  1 00:00:08 2030",
            "Mon, 31 Dec 2029 23:59:59 GMT",
        ] {
            assert_eq!(retry_after(invalid, now), Duration::ZERO, "{invalid}");
        }
        let max = Duration::from_secs(2_147_483);
        assert_eq!(retry_after(&"9".repeat(100), now), max);
        assert_eq!(retry_after("2147484", now), max);
        assert_eq!(retry_after("Wed, 01 Jan 2031 00:00:00 GMT", now), max);
        assert_eq!(
            retry_after("Tue, 01 Jan 2030 00:00:08 GMT", now),
            Duration::from_secs(8)
        );
        assert_eq!(retry_after(" \t0003 ", now), Duration::from_secs(3));
    }
}
