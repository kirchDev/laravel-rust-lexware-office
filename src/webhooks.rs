use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::axum::{body::to_bytes, extract::Request};
use laravel::http::{HeaderMap, StatusCode};
use laravel::{config, event};
use openssl::{
    hash::MessageDigest,
    pkey::{Id, PKey, Public},
    rsa::{Padding, Rsa},
    sign::Verifier,
};

use crate::LexwareOfficeConfig;
use crate::data::{Record, WebhookPayload};
use crate::events::{EventType, WebhookReceived};

const PUBLIC_KEY: &[u8] = include_bytes!("../resources/webhook-public.pem");
const KEY_ERROR: &str = "Webhook verification requires a readable RSA public key.";

pub(crate) async fn probe() -> StatusCode {
    StatusCode::NO_CONTENT
}

pub(crate) async fn receive(request: Request) -> laravel::Result<StatusCode> {
    let Some(signature) = decode_signature(request.headers()) else {
        return Ok(StatusCode::UNAUTHORIZED);
    };

    let app_config = config::config();
    let config = app_config.section::<LexwareOfficeConfig>();
    let path = config
        .webhook_public_key_path
        .as_deref()
        .filter(|path| !path.to_str().is_some_and(|text| text.trim().is_empty()));
    let key = match path {
        Some(path) => {
            let pem = tokio::fs::read(path).await.map_err(|error| {
                laravel::Error::new(StatusCode::INTERNAL_SERVER_ERROR, error).context(KEY_ERROR)
            })?;
            public_key(&pem)?
        }
        None => public_key(PUBLIC_KEY)?,
    };

    let Ok(body) = to_bytes(request.into_body(), usize::MAX).await else {
        return Ok(StatusCode::BAD_REQUEST);
    };

    let key_error =
        |error| laravel::Error::new(StatusCode::INTERNAL_SERVER_ERROR, error).context(KEY_ERROR);
    let mut verifier = Verifier::new(MessageDigest::sha512(), &key).map_err(key_error)?;
    verifier
        .set_rsa_padding(Padding::PKCS1)
        .map_err(key_error)?;
    if !verifier
        .verify_oneshot(&signature, &compact(&body))
        .unwrap_or(false)
    {
        return Ok(StatusCode::UNAUTHORIZED);
    }

    let Ok(payload) = WebhookPayload::from_json(&body) else {
        return Ok(StatusCode::BAD_REQUEST);
    };
    if config
        .webhook_organization_id
        .as_deref()
        .filter(|id| !id.trim().is_empty())
        .is_some_and(|id| id != payload.organization_id)
    {
        return Ok(StatusCode::FORBIDDEN);
    }

    let kind = EventType::from_wire(&payload.event_type);
    event::dispatch(WebhookReceived {
        payload: payload.clone(),
    })
    .await?;
    if let Some(kind) = kind {
        kind.dispatch(payload).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

fn decode_signature(headers: &HeaderMap) -> Option<Vec<u8>> {
    let values = headers.get_all("X-Lxo-Signature");
    let mut values = values.iter();
    let header = values.next()?.as_bytes();
    if values.next().is_some() || header.is_empty() {
        return None;
    }
    let decoded = STANDARD.decode(header).ok()?;
    (STANDARD.encode(&decoded).as_bytes() == header).then_some(decoded)
}

fn public_key(pem: &[u8]) -> laravel::Result<PKey<Public>> {
    let pem = pem.trim_ascii_start();
    let key = if pem.starts_with(b"-----BEGIN PUBLIC KEY-----") {
        PKey::public_key_from_pem(pem).ok()
    } else if pem.starts_with(b"-----BEGIN RSA PUBLIC KEY-----") {
        Rsa::public_key_from_pem_pkcs1(pem)
            .and_then(PKey::from_rsa)
            .ok()
    } else {
        None
    };
    key.filter(|key| key.id() == Id::RSA)
        .ok_or_else(|| laravel::Error::msg(KEY_ERROR))
}

fn json_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

fn compact(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut in_string = false;
    let mut escaped = false;
    for &byte in body {
        if in_string {
            out.push(byte);
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
        } else if !json_whitespace(byte) {
            out.push(byte);
            in_string = byte == b'"';
        }
    }
    out
}
