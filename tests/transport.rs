mod common;

use std::time::{Duration, UNIX_EPOCH};

use laravel::{http::client, testing::prelude::*};
use laravel_lexware_office::{
    Client, LexwareOfficeConfig, LexwareOfficeException as Error,
    data::{Contact, Record},
};
use serde_json::json;
use tokio::time::{Instant, timeout};

use common::{ID, fake, fixture, response};

#[laravel::test(app = common::create)]
async fn maps_statuses_and_preserves_messages_and_both_issue_formats(_app: Application) {
    let statuses = [400, 406, 422, 401, 403, 404, 409, 429, 500, 302];
    let sequence = client::sequence()
        .push(response("error-codes-legacy-error-response", 400))
        .push(response("error-codes-regular-error-response", 406))
        .push(client::response().status(422).json(json!({
            "details": [{"field":"a"}, "irrelevant", {"message":"b"}]
        })));
    let fake = fake(
        statuses[3..]
            .iter()
            .fold(sequence, |seq, &status| {
                seq.push(client::response().status(status).body("<html>error</html>"))
            })
            .push(client::response().body("[]"))
            .push(client::response().body(r#"{"roles":{}}"#)),
    );
    let cfg = laravel::config::config();
    let mut config = cfg.section::<LexwareOfficeConfig>().clone();
    config.max_retries = 0;
    let sdk = Client::new(config);

    for status in statuses {
        let error = sdk.contacts().get(ID).await.unwrap_err();
        assert_eq!(error.status(), Some(status));
        match status {
            400 => {
                assert!(matches!(error, Error::Validation(_)));
                assert_eq!(
                    error.issues(),
                    common::json("error-codes-legacy-error-response")["IssueList"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .collect::<Vec<_>>()
                );
            }
            406 => {
                let body = common::json("error-codes-regular-error-response");
                assert!(matches!(error, Error::Validation(_)));
                assert_eq!(
                    error.issues(),
                    body["details"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .collect::<Vec<_>>()
                );
                assert_eq!(error.error(), body.as_object().unwrap());
                assert_eq!(error.to_string(), body["message"].as_str().unwrap());
            }
            422 => assert_eq!(
                error.issues(),
                [&json!({"field": "a"}), &json!({"message":"b"})]
            ),
            401 | 403 => assert!(matches!(error, Error::Unauthorized(_))),
            404 => assert!(matches!(error, Error::NotFound(_))),
            409 => assert!(matches!(error, Error::Conflict(_))),
            429 => assert!(matches!(error, Error::RateLimited(_))),
            500 => assert!(matches!(error, Error::Server(_))),
            302 => assert!(matches!(error, Error::Unexpected(_))),
            _ => unreachable!(),
        }
        if status >= 401 && status != 406 && status != 422 {
            assert!(error.error().is_empty());
            assert_eq!(error.to_string(), format!("Lexware Office HTTP {status}"));
        }
    }

    for _ in 0..2 {
        assert!(matches!(
            sdk.contacts().get(ID).await,
            Err(Error::MalformedResponse { status: 200, .. })
        ));
    }
    fake.assert_sent_count(12);
}

#[laravel::test(app = common::create)]
async fn retries_get_and_throttled_writes_but_preserves_connection_failures(_app: Application) {
    let fake = fake(
        client::sequence()
            .push(client::response().status(503))
            .push(client::response().status(429))
            .push(response("contacts-get", 200))
            .push(client::response().status(504))
            .push(client::failed_connection())
            .push(client::response().status(429))
            .push(response("contacts-create-response", 201)),
    );
    let sdk = Client::resolve().await.unwrap();
    let data = Contact::from_json(fixture("contacts-create-request.json")).unwrap();

    sdk.contacts().get(ID).await.unwrap();
    fake.assert_sent_count(3);
    assert!(matches!(
        sdk.contacts().create(&data).await,
        Err(Error::Server(_))
    ));
    fake.assert_sent_count(4);
    let error = sdk.contacts().get(ID).await.unwrap_err();
    assert!(matches!(error, Error::Connection(_)));
    assert!(std::error::Error::source(&error).is_some());
    fake.assert_sent_count(5);
    sdk.contacts().create(&data).await.unwrap();
    fake.assert_sent_count(7);
    let sent = fake.sent();
    assert_eq!(sent[5].body(), sent[6].body());
    assert_eq!(sent[5].url(), sent[6].url());
}

fn retry_writes() -> Application {
    common::changing(|config| {
        config.retry_writes = true;
        config.max_retries = 2;
        config.retry_delay_ms = 200;
    })
    .create()
}

#[laravel::test(app = retry_writes)]
async fn honors_retry_after_and_stops_after_the_additional_attempt_budget(_app: Application) {
    tokio::time::pause();
    let fake = fake(
        client::sequence()
            .push(client::response().status(503).header("Retry-After", "2"))
            .push(
                client::response()
                    .status(500)
                    .header("Retry-After", "invalid"),
            )
            .push(client::response().status(429))
            .push(response("contacts-create-response", 201)),
    );
    let sdk = Client::resolve().await.unwrap();
    let contact = Contact::from_json(fixture("contacts-create-request.json")).unwrap();

    let start = Instant::now();
    assert!(matches!(
        sdk.contacts().create(&contact).await,
        Err(Error::RateLimited(_))
    ));
    assert!(start.elapsed() >= Duration::from_millis(2400));
    assert!(start.elapsed() < Duration::from_millis(2410));
    fake.assert_sent_count(3);
    let requests = fake.sent();
    for request in &requests[1..] {
        assert_eq!(request.body(), requests[0].body());
        assert_eq!(request.url(), requests[0].url());
    }
}

#[laravel::test(app = common::create)]
async fn a_cancelled_wait_sends_no_retry_and_http_dates_set_the_minimum_delay(app: Application) {
    tokio::time::pause();
    app.freeze_second();
    let now = laravel::now().timestamp().as_second() as u64;
    let future = httpdate::fmt_http_date(UNIX_EPOCH + Duration::from_secs(now + 60));
    let past = "Wed, 21 Oct 2015 07:28:00 GMT";
    let fake = fake(
        client::sequence()
            .push(
                client::response()
                    .status(429)
                    .header("Retry-After", &future),
            )
            .push(
                client::response()
                    .status(503)
                    .header("Retry-After", &future),
            )
            .push(client::response().status(503).header("Retry-After", past))
            .push(response("contacts-get", 200)),
    );
    let sdk = Client::resolve().await.unwrap();
    let contacts = sdk.contacts();

    assert!(
        timeout(Duration::from_secs(1), contacts.get(ID))
            .await
            .is_err()
    );
    fake.assert_sent_count(1);
    let start = Instant::now();
    contacts.get(ID).await.unwrap();
    assert!((Duration::from_secs(60)..Duration::from_secs(61)).contains(&start.elapsed()));
    fake.assert_sent_count(4);
}

#[laravel::test(app = common::create)]
async fn requires_credentials_before_http(_app: Application) {
    let http = client::fake().prevent_stray_requests();
    let config = laravel::config::config();
    for key in [None, Some(" \t".to_owned())] {
        let mut settings = config.section::<LexwareOfficeConfig>().clone();
        settings.api_key = key;
        let error = Client::new(settings).contacts().get(ID).await.unwrap_err();
        assert!(matches!(error, Error::Unauthorized(_)));
        assert_eq!(error.status(), None);
    }
    http.assert_nothing_sent();
}

#[laravel::test]
async fn loads_contract_defaults_from_the_provider() {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .replace_env(laravel::config::Env::default())
        .with_providers(|providers| {
            providers.add(laravel_lexware_office::LexwareOfficeServiceProvider);
        })
        .create();
    let config = app.config().section::<LexwareOfficeConfig>();
    assert_eq!(config.api_key, None);
    assert_eq!(config.base_url, "https://api.lexware.io");
    assert_eq!(config.timeout, 30);
    assert_eq!(config.cache_store, None);
    assert_eq!(config.requests_per_second, 2);
    assert_eq!(config.max_retries, 3);
    assert_eq!(config.retry_delay_ms, 500);
    assert!(!config.retry_writes);
    assert!(!config.webhook_enabled);
    assert_eq!(config.webhook_path, "webhooks/lexware-office");
    assert_eq!(config.webhook_public_key_path, None);
    assert_eq!(config.webhook_organization_id, None);
}

#[laravel::test(app = common::create)]
async fn adds_v1_to_the_path_once_and_keeps_gateway_prefixes(_app: Application) {
    let fake = client::fake()
        .with("https://v1/v1/*", response("contacts-get", 200))
        .with("https://example.test/gw/*", response("contacts-get", 200))
        .prevent_stray_requests();
    let config = laravel::config::config();
    for (base, expected) in [
        ("https://v1", "https://v1/v1"),
        ("https://example.test/gw///", "https://example.test/gw/v1"),
        ("https://example.test/gw/v1/", "https://example.test/gw/v1"),
        (
            "https://example.test/gw/v1/v1/",
            "https://example.test/gw/v1/v1",
        ),
    ] {
        let mut settings = config.section::<LexwareOfficeConfig>().clone();
        settings.base_url = base.into();
        Client::new(settings).contacts().get(ID).await.unwrap();
        assert_eq!(
            fake.sent().last().unwrap().url(),
            format!("{expected}/contacts/{ID}")
        );
    }

    let mut invalid = config.section::<LexwareOfficeConfig>().clone();
    invalid.base_url = "https://example.test/gw?param=1".into();
    assert!(matches!(
        Client::new(invalid).contacts().get(ID).await,
        Err(Error::Configuration(_))
    ));
    fake.assert_sent_count(4);
}

#[laravel::test(app = common::create)]
async fn forwards_arbitrary_precision_numbers_without_changing_numeric_looking_text(
    _app: Application,
) {
    let fake = fake(client::sequence().push(response("articles-update-response", 200)));
    let sdk = Client::resolve().await.unwrap();
    let source = fixture("articles-update-request.json")
        .replace("61.90", "123456789012345678.123456789012345678")
        .replace("73.66", "7.3660E+01")
        .replace(r#""Internal note""#, r#""3e-80 = \"61.90\"""#);
    let article = laravel_lexware_office::data::Article::from_json(source).unwrap();
    sdk.articles().update(ID, &article).await.unwrap();

    let requests = fake.sent();
    let body = std::str::from_utf8(requests[0].body()).unwrap();
    assert!(body.contains(r#""netPrice":123456789012345678.123456789012345678"#));
    assert!(body.contains(r#""grossPrice":7.3660E+01"#));
    assert!(body.contains(r#""note":"3e-80 = \"61.90\"""#));
}

#[laravel::test(app = common::create)]
async fn retains_numeric_lexemes_and_container_identity_in_the_full_error_and_issues(
    _app: Application,
) {
    let fake = fake(client::sequence().push(client::response().status(406).body(
        r#"{"traceId":"trace","IssueList":[[],1,"text",null,
        {"additionalData":{},"args":[],"amount":9007199254740993.125,"signedZero":-0,"exp":7.3660E+01}]}"#,
    )));
    let sdk = Client::resolve().await.unwrap();
    let error = sdk.articles().get(ID).await.unwrap_err();
    assert_eq!(error.error()["traceId"], "trace");
    assert_eq!(error.error()["IssueList"].as_array().unwrap().len(), 5);
    let issues = error.issues();
    let [issue] = issues.as_slice() else {
        panic!("expected exactly one issue object")
    };
    assert!(issue["additionalData"].is_object());
    assert!(issue["args"].is_array());
    for (key, value) in [
        ("amount", "9007199254740993.125"),
        ("signedZero", "-0"),
        ("exp", "7.3660E+01"),
    ] {
        assert_eq!(issue[key].as_number().unwrap().as_str(), value);
        assert_eq!(serde_json::to_string(&issue[key]).unwrap(), value);
    }
    fake.assert_sent_count(1);
}

#[laravel::test]
async fn parses_off_switches_and_defaults_blank_optional_environment_settings() {
    let app = common::configure()
        .with_envs([
            ("LEXWARE_OFFICE_RETRY_WRITES", " OFF "),
            ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "oFf"),
            ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", " 02 "),
            ("LEXWARE_OFFICE_WEBHOOK_PUBLIC_KEY_PATH", " "),
            ("LEXWARE_OFFICE_WEBHOOK_ORGANIZATION_ID", "   "),
            ("LEXWARE_OFFICE_CACHE_STORE", " "),
            ("LEXWARE_OFFICE_WEBHOOK_PATH", " "),
        ])
        .create();
    let config = app.config().section::<LexwareOfficeConfig>();
    assert!(!config.retry_writes);
    assert!(!config.webhook_enabled);
    assert_eq!(config.requests_per_second, 2);
    assert_eq!(config.webhook_public_key_path, None);
    assert_eq!(config.webhook_organization_id, None);
    assert_eq!(config.cache_store, None);
    assert_eq!(config.webhook_path, "webhooks/lexware-office");

    app.scope(async || {
        let fake = fake(
            client::sequence()
                .push(client::response().status(504))
                .push(response("contacts-create-response", 201)),
        );
        let sdk = Client::resolve().await.unwrap();
        let contact = Contact::from_json(fixture("contacts-create-request.json")).unwrap();
        assert!(matches!(
            sdk.contacts().create(&contact).await,
            Err(Error::Server(_))
        ));
        fake.assert_sent_count(1);
    })
    .await;
    app.post("/webhooks/lexware-office")
        .await
        .assert_status(404);
}

#[laravel::test]
async fn rejects_invalid_and_overflowing_environment_settings_on_boot() {
    for (key, value) in [
        ("LEXWARE_OFFICE_RETRY_WRITES", "maybe"),
        ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "(false)"),
        ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", "skip"),
        ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", "-1"),
        ("LEXWARE_OFFICE_RETRY_DELAY_MS", "2147483648"),
        (
            "LEXWARE_OFFICE_RETRY_DELAY_MS",
            "999999999999999999999999999999",
        ),
        ("LEXWARE_OFFICE_MAX_RETRIES", "+1"),
        ("LEXWARE_OFFICE_TIMEOUT", "0"),
        (
            "LEXWARE_OFFICE_BASE_URL",
            "https://user:secret@example.test",
        ),
    ] {
        let app = common::configure()
            .with_envs([(key, value)])
            .with_config(|config, _| {
                config.section_mut::<LexwareOfficeConfig>().max_retries = 1;
            })
            .create();
        let error = app.boot().await.unwrap_err();
        assert!(error.to_string().contains(key), "{key}={value}: {error}");
        assert!(!error.to_string().contains("secret"));
    }
    let env = laravel::config::Env::from_iter([
        ("LEXWARE_OFFICE_RETRY_WRITES", "yEs"),
        ("LEXWARE_OFFICE_WEBHOOK_ENABLED", "1"),
        ("LEXWARE_OFFICE_MAX_RETRIES", "2147483647"),
        ("LEXWARE_OFFICE_TIMEOUT", "1"),
    ]);
    let settings = LexwareOfficeConfig::from_env(&env).unwrap();
    assert!(settings.retry_writes && settings.webhook_enabled);
    assert_eq!(settings.max_retries, 2_147_483_647);
    assert_eq!(settings.timeout, 1);
}

#[laravel::test]
async fn preserves_a_gateway_prefix_that_ends_in_v1_when_loaded_from_env() {
    let app = common::configure()
        .with_envs([(
            "LEXWARE_OFFICE_BASE_URL",
            "https://lexware.example/gw/v1/v1///",
        )])
        .create();
    app.scope(async || {
        let fake = client::fake()
            .with(
                "https://lexware.example/gw/*",
                response("contacts-get", 200),
            )
            .prevent_stray_requests();
        Client::resolve()
            .await
            .unwrap()
            .contacts()
            .get(ID)
            .await
            .unwrap();
        let requests = fake.sent();
        assert_eq!(
            requests[0].url(),
            format!("https://lexware.example/gw/v1/v1/contacts/{ID}")
        );
    })
    .await;
}

#[laravel::test]
async fn framework_null_and_empty_environment_literals_use_the_package_defaults() {
    for literal in ["null", "(null)", "empty", "(empty)", "NuLl", "(EmPtY)"] {
        let app = common::configure()
            .with_envs([
                ("LEXWARE_OFFICE_TIMEOUT", literal),
                ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", literal),
                ("LEXWARE_OFFICE_WEBHOOK_ENABLED", literal),
                ("LEXWARE_OFFICE_WEBHOOK_ORGANIZATION_ID", literal),
            ])
            .create();
        app.boot().await.unwrap();
        let settings = app.config().section::<LexwareOfficeConfig>();
        assert_eq!(settings.timeout, 30);
        assert_eq!(settings.requests_per_second, 2);
        assert!(!settings.webhook_enabled);
        assert_eq!(settings.webhook_organization_id, None);
    }
}
