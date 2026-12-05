mod common;

use std::io::Write;
use std::sync::{Arc, Mutex, OnceLock};

use base64::{Engine, engine::general_purpose::STANDARD};
use laravel::{event, http::Method, testing::prelude::*};
use laravel_lexware_office::events::*;
use openssl::{
    hash::MessageDigest,
    pkey::{PKey, Private},
    rsa::Rsa,
    sign::Signer,
};
use tempfile::NamedTempFile;

const PATH: &str = "/hooks/accounting";

fn enabled() -> Application {
    common::configure()
        .with_envs([
            ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true"),
            ("LEXWARE_OFFICE_WEBHOOK_PATH", PATH),
        ])
        .create()
}

fn tenant_restricted() -> Application {
    common::configure()
        .with_envs([
            ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true"),
            (
                "LEXWARE_OFFICE_WEBHOOK_ORGANIZATION_ID",
                "another-organization",
            ),
        ])
        .create()
}

fn override_key() -> &'static (PKey<Private>, NamedTempFile) {
    static KEY: OnceLock<(PKey<Private>, NamedTempFile)> = OnceLock::new();
    KEY.get_or_init(|| {
        let private = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
        let mut public = NamedTempFile::new().unwrap();
        public
            .write_all(&private.public_key_to_pem().unwrap())
            .unwrap();
        (private, public)
    })
}

fn with_override_key() -> Application {
    common::configure()
        .with_envs([
            ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true"),
            ("LEXWARE_OFFICE_WEBHOOK_PATH", PATH),
            (
                "LEXWARE_OFFICE_WEBHOOK_PUBLIC_KEY_PATH",
                override_key().1.path().to_str().unwrap(),
            ),
        ])
        .create()
}

fn sign(body: &str) -> String {
    let mut signer = Signer::new(MessageDigest::sha512(), &override_key().0).unwrap();
    STANDARD.encode(signer.sign_oneshot_to_vec(body.as_bytes()).unwrap())
}

fn official_header() -> String {
    common::fixture("webhook-signature.txt")
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace())
        .collect()
}

#[laravel::test(app = common::create)]
async fn does_not_register_webhook_routes_by_default(app: Application) {
    app.request(Method::HEAD, "/webhooks/lexware-office")
        .await
        .assert_status(404);
    app.post("/webhooks/lexware-office")
        .await
        .assert_status(404);
}

#[laravel::test(app = enabled)]
async fn answers_an_unsigned_head_probe_and_verifies_the_official_signature(app: Application) {
    let events = event::fake();
    app.request(Method::HEAD, PATH).await.assert_no_content();
    app.get(PATH).await.assert_status(405);
    events.assert_nothing_dispatched();

    let body = common::fixture("webhook-signed.json");
    let payload = common::json("webhook-signed");
    let header = official_header();
    let spaced = format!(" \t{}\r\n", body.replace(',', ",\n\t"));
    for body in [body, spaced] {
        app.post(PATH)
            .header("Content-Type", "application/json")
            .header("X-Lxo-Signature", &header)
            .header("Sec-Fetch-Site", "cross-site")
            .body(body)
            .await
            .assert_no_content();
    }

    events
        .assert_dispatched_times::<WebhookReceived>(2)
        .assert_dispatched_times::<ContactCreated>(2)
        .assert_dispatched_where::<ContactCreated>(|event| {
            event.payload.resource_id == payload["resourceId"]
                && event.payload.event_date == payload["eventDate"]
        });
}

#[laravel::test(app = enabled)]
async fn rejects_bad_signatures_before_parsing_the_post_body(app: Application) {
    let events = event::fake();
    let header = official_header();
    for (signature, body) in [
        ("", common::fixture("webhook-signed.json")),
        ("%", "{invalid JSON".to_owned()),
        (header.as_str(), common::fixture("webhook-contact.json")),
        (header.as_str(), "{invalid JSON".to_owned()),
    ] {
        app.post(PATH)
            .header("Content-Type", "application/json")
            .header("X-Lxo-Signature", signature)
            .body(body)
            .await
            .assert_status(401);
    }
    app.post(PATH).body("{").await.assert_status(401);
    events.assert_nothing_dispatched();
}

#[laravel::test(app = tenant_restricted)]
async fn rejects_a_signed_event_for_another_organization(app: Application) {
    let events = event::fake();
    app.post("/webhooks/lexware-office")
        .header("X-Lxo-Signature", official_header())
        .body(common::fixture("webhook-signed.json"))
        .await
        .assert_status(403);
    events.assert_nothing_dispatched();
}

#[laravel::test(app = with_override_key)]
async fn preserves_escapes_text_bytes_and_unknown_names_and_rejects_signed_malformed_payloads(
    app: Application,
) {
    let events = event::fake();
    let signed = r#"{"eventType":"future.event","eventDate":"2018-07-03T17:11:21.348+02:00","organizationId":"org","resourceId":"résumé  \"x\" \\ \u003c"}"#;
    let pretty = signed.replace(r#","eventDate""#, ", \n\t\"eventDate\"");
    app.post(PATH)
        .header("Content-Type", "application/json")
        .header("X-Lxo-Signature", sign(signed))
        .body(pretty)
        .await
        .assert_no_content();
    events
        .assert_dispatched_times::<WebhookReceived>(1)
        .assert_dispatched_where::<WebhookReceived>(|event| {
            event.payload.event_type == "future.event"
                && event.payload.resource_id == "résumé  \"x\" \\ <"
        })
        .assert_not_dispatched::<ContactCreated>();

    // The parsed values would be equal, but replacing the escape changes the signed bytes.
    app.post(PATH)
        .header("X-Lxo-Signature", sign(signed))
        .body(signed.replace(r"\u003c", "<"))
        .await
        .assert_status(401);
    for body in ["{}", "[]", "{"] {
        app.post(PATH)
            .header("Content-Type", "application/json")
            .header("X-Lxo-Signature", sign(body))
            .body(body)
            .await
            .assert_status(400);
    }
    events.assert_dispatched_times::<WebhookReceived>(1);
}

#[laravel::test(app = with_override_key)]
async fn dispatches_every_documented_typed_event(app: Application) {
    let events = event::fake();
    let mut payload = common::json("webhook-contact");
    for &kind in EventType::ALL {
        let event_name = kind.as_str();
        assert_eq!(serde_json::to_value(kind).unwrap(), event_name);
        assert_eq!(EventType::from_wire(event_name), Some(kind));
        payload["eventType"] = serde_json::json!(event_name);
        let body = payload.to_string();
        app.post(PATH)
            .header("X-Lxo-Signature", sign(&body))
            .body(body)
            .await
            .assert_no_content();
    }

    events.assert_dispatched_times::<WebhookReceived>(42);
    events
        .assert_dispatched_times::<ArticleCreated>(1)
        .assert_dispatched_times::<ArticleChanged>(1)
        .assert_dispatched_times::<ArticleDeleted>(1)
        .assert_dispatched_times::<ContactCreated>(1)
        .assert_dispatched_times::<ContactChanged>(1)
        .assert_dispatched_times::<ContactDeleted>(1)
        .assert_dispatched_times::<CreditNoteCreated>(1)
        .assert_dispatched_times::<CreditNoteChanged>(1)
        .assert_dispatched_times::<CreditNoteDeleted>(1)
        .assert_dispatched_times::<CreditNoteStatusChanged>(1)
        .assert_dispatched_times::<DeliveryNoteCreated>(1)
        .assert_dispatched_times::<DeliveryNoteChanged>(1)
        .assert_dispatched_times::<DeliveryNoteDeleted>(1)
        .assert_dispatched_times::<DeliveryNoteStatusChanged>(1)
        .assert_dispatched_times::<DownPaymentInvoiceCreated>(1)
        .assert_dispatched_times::<DownPaymentInvoiceChanged>(1)
        .assert_dispatched_times::<DownPaymentInvoiceDeleted>(1)
        .assert_dispatched_times::<DownPaymentInvoiceStatusChanged>(1)
        .assert_dispatched_times::<DunningCreated>(1)
        .assert_dispatched_times::<DunningChanged>(1)
        .assert_dispatched_times::<DunningDeleted>(1)
        .assert_dispatched_times::<InvoiceCreated>(1)
        .assert_dispatched_times::<InvoiceChanged>(1)
        .assert_dispatched_times::<InvoiceDeleted>(1)
        .assert_dispatched_times::<InvoiceStatusChanged>(1)
        .assert_dispatched_times::<OrderConfirmationCreated>(1)
        .assert_dispatched_times::<OrderConfirmationChanged>(1)
        .assert_dispatched_times::<OrderConfirmationDeleted>(1)
        .assert_dispatched_times::<OrderConfirmationStatusChanged>(1)
        .assert_dispatched_times::<PaymentChanged>(1)
        .assert_dispatched_times::<QuotationCreated>(1)
        .assert_dispatched_times::<QuotationChanged>(1)
        .assert_dispatched_times::<QuotationDeleted>(1)
        .assert_dispatched_times::<QuotationStatusChanged>(1)
        .assert_dispatched_times::<RecurringTemplateCreated>(1)
        .assert_dispatched_times::<RecurringTemplateChanged>(1)
        .assert_dispatched_times::<RecurringTemplateDeleted>(1)
        .assert_dispatched_times::<TokenRevoked>(1)
        .assert_dispatched_times::<VoucherCreated>(1)
        .assert_dispatched_times::<VoucherChanged>(1)
        .assert_dispatched_times::<VoucherDeleted>(1)
        .assert_dispatched_times::<VoucherStatusChanged>(1);
}

#[laravel::test]
async fn dispatches_the_generic_event_before_running_typed_listeners() {
    let order = Arc::new(Mutex::new(Vec::new()));
    let observations = order.clone();
    let app = common::configure()
        .with_envs([("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true")])
        .with_events(move |events, _| {
            let generic = order.clone();
            events.listen(move |_: event::Event<WebhookReceived>| {
                let generic = generic.clone();
                async move { generic.lock().unwrap().push("generic") }
            });
            events.listen(move |_: event::Event<ContactCreated>| {
                let order = order.clone();
                async move { order.lock().unwrap().push("typed") }
            });
        })
        .create();
    app.post("/webhooks/lexware-office")
        .header("X-Lxo-Signature", official_header())
        .body(common::fixture("webhook-signed.json"))
        .await
        .assert_no_content();
    assert_eq!(*observations.lock().unwrap(), ["generic", "typed"]);
}

#[laravel::test(app = enabled)]
async fn rejects_unpadded_whitespace_urlsafe_and_noncanonical_signatures(app: Application) {
    let events = event::fake();
    let official = official_header();
    let unpadded = official.trim_end_matches('=');
    assert_ne!(unpadded, official);
    let mut whitespace = official.clone();
    whitespace.insert(8, '\t');
    let urlsafe = official.replace('+', "-").replace('/', "_");
    assert_ne!(urlsafe, official);

    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bad_bits = official.as_bytes().to_vec();
    let position = unpadded.len() - 1;
    let symbol = alphabet
        .iter()
        .position(|byte| *byte == bad_bits[position])
        .unwrap();
    bad_bits[position] = alphabet[symbol + 1];
    let bad_bits = String::from_utf8(bad_bits).unwrap();

    for header in [unpadded, &whitespace, &urlsafe, &bad_bits] {
        app.post(PATH)
            .header("X-Lxo-Signature", header)
            .body(common::fixture("webhook-signed.json"))
            .await
            .assert_status(401);
    }
    events.assert_nothing_dispatched();
}

#[laravel::http::middleware]
async fn duplicate_signature(
    mut request: laravel::http::Request,
    next: laravel::http::Next,
) -> laravel::http::Response {
    if let Some(signature) = request.headers().get("X-Lxo-Signature").cloned() {
        request.headers_mut().append("X-Lxo-Signature", signature);
    }
    next.run(request).await
}

#[laravel::test]
async fn rejects_duplicate_signature_headers_before_dispatch() {
    let app = common::configure()
        .with_envs([("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true")])
        .with_middleware(|middleware, _| {
            middleware.append(duplicate_signature);
        })
        .create();
    app.scope(async || {
        let events = event::fake();
        app.post("/webhooks/lexware-office")
            .header("X-Lxo-Signature", official_header())
            .body(common::fixture("webhook-signed.json"))
            .await
            .assert_status(401);
        events.assert_nothing_dispatched();
    })
    .await;
}

#[laravel::test]
async fn accepts_the_official_signature_with_blank_optional_webhook_settings() {
    let app = common::configure()
        .with_envs([
            ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "yes"),
            ("LEXWARE_OFFICE_WEBHOOK_ORGANIZATION_ID", "  "),
            ("LEXWARE_OFFICE_WEBHOOK_PUBLIC_KEY_PATH", " "),
        ])
        .create();
    app.scope(async || {
        let events = event::fake();
        app.post("/webhooks/lexware-office")
            .header("X-Lxo-Signature", official_header())
            .body(common::fixture("webhook-signed.json"))
            .await
            .assert_no_content();
        events.assert_dispatched_times::<ContactCreated>(1);
    })
    .await;
}

#[laravel::test]
async fn reports_an_unreadable_malformed_or_non_rsa_override_as_a_configuration_error() {
    use openssl::{
        ec::{EcGroup, EcKey},
        nid::Nid,
    };

    let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
    let ec = PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap();
    let mut wrong_kind = NamedTempFile::new().unwrap();
    wrong_kind
        .write_all(&ec.public_key_to_pem().unwrap())
        .unwrap();
    let mut malformed = NamedTempFile::new().unwrap();
    malformed.write_all(b"not a PEM").unwrap();
    let missing = tempfile::tempdir().unwrap().path().join("missing.pem");

    for path in [wrong_kind.path(), malformed.path(), &missing] {
        let app = common::configure()
            .with_envs([
                ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "true"),
                (
                    "LEXWARE_OFFICE_WEBHOOK_PUBLIC_KEY_PATH",
                    path.to_str().unwrap(),
                ),
            ])
            .create();
        app.scope(async || {
            let events = event::fake();
            app.request(Method::HEAD, "/webhooks/lexware-office")
                .await
                .assert_no_content();
            app.post("/webhooks/lexware-office")
                .header("X-Lxo-Signature", official_header())
                .body(common::fixture("webhook-signed.json"))
                .await
                .assert_status(500);
            events.assert_nothing_dispatched();
        })
        .await;
    }
}
