mod common;

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::task::Poll;
use std::time::Duration;

use laravel::cache::{self, DiscardStore, MemoryStore, Store};
use laravel::config::cache::StoreConfig;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use laravel_lexware_office::{Client, LexwareOfficeConfig, LexwareOfficeException as Error};
use sha2::{Digest, Sha256};
use tokio::time::{Instant, advance};

use common::{ID, KEY, response};

const STORE: &str = "lexware-test";
const PREFIX: &str = "fixture-cache:";

fn configure(rate: &str) -> ApplicationBuilder {
    common::configure()
        .with_config(move |config, _| {
            config.cache.prefix = PREFIX.to_owned();
            config.cache.add_store(STORE, StoreConfig::Memory);
        })
        .with_envs([
            ("LEXWARE_OFFICE_CACHE_STORE", STORE),
            ("LEXWARE_OFFICE_REQUESTS_PER_SECOND", rate),
        ])
}

fn window(second: i64) -> String {
    let digest: String = Sha256::digest(KEY)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    format!("lexware-office:rate:{digest}:{second}")
}

fn start() -> Timestamp {
    "2030-01-01T00:00:00Z".parse().unwrap()
}

async fn get(app: &Application) {
    app.scope(async || {
        Client::resolve()
            .await
            .unwrap()
            .contacts()
            .get(ID)
            .await
            .unwrap();
    })
    .await;
}

async fn install_shared_store(app: &Application, store: MemoryStore) -> client::HttpFake {
    app.scope(async || {
        cache::manager().add_store(STORE, store);
        client::fake()
            .with(
                "https://lexware.example/v1/*",
                response("contacts-get", 200),
            )
            .prevent_stray_requests()
    })
    .await
}

async fn drive_pending(future: std::pin::Pin<&mut impl Future>) {
    // Let application scopes, the HTTP fake and zero-delay retries finish their pending work.
    tokio::select! {
        biased;
        _ = future => panic!("pacing completed with the current window still saturated"),
        () = tokio::time::sleep(Duration::from_millis(2)) => {}
    }
}

#[laravel::test]
async fn separate_applications_share_one_integer_counter_with_a_limit_per_second() {
    tokio::time::pause();
    let first = configure("2").create();
    let second = configure("2").create();
    let start = start();
    let epoch = start.as_second();
    first.travel_to(start);
    second.travel_to(start);
    let store = MemoryStore::default();
    let first_http = install_shared_store(&first, store.clone()).await;
    let second_http = install_shared_store(&second, store.clone()).await;

    get(&first).await;
    get(&second).await;
    let batch = async {
        tokio::join!(get(&first), get(&second), get(&first));
    };
    futures_util::pin_mut!(batch);
    let sent = || first_http.sent().len() + second_http.sent().len();
    drive_pending(batch.as_mut()).await;
    assert_eq!(sent(), 2);

    first
        .scope(async || {
            let raw = store
                .get(&format!("{PREFIX}{}", window(epoch)))
                .await
                .unwrap();
            assert_eq!(raw.as_deref(), Some("5"));
        })
        .await;

    advance(Duration::from_millis(995)).await;
    assert!(matches!(futures_util::poll!(&mut batch), Poll::Pending));
    assert_eq!(sent(), 2);
    first.travel(1.second());
    second.travel(1.second());
    advance(Duration::from_millis(55)).await;
    drive_pending(batch.as_mut()).await;
    assert_eq!(sent(), 4);
    first
        .scope(async || {
            let repo = cache::store(STORE).unwrap();
            assert_eq!(repo.get::<i64>(&window(epoch)).await.unwrap(), Some(5));
            assert_eq!(repo.get::<i64>(&window(epoch + 1)).await.unwrap(), Some(3));
        })
        .await;

    first.travel(1.second());
    second.travel(1.second());
    advance(Duration::from_millis(1055)).await;
    batch.await;
    assert_eq!(sent(), 5);
    first
        .scope(async || {
            let repo = cache::store(STORE).unwrap();
            assert_eq!(repo.get::<i64>(&window(epoch)).await.unwrap(), None);
            assert_eq!(repo.get::<i64>(&window(epoch + 2)).await.unwrap(), Some(1));
        })
        .await;
}

#[laravel::test]
async fn upload_retries_spend_another_counter_and_keep_the_same_multipart_request() {
    let app = configure("1").create();
    app.travel_to(start());
    app.scope(async || {
        tokio::time::pause();
        let http = common::fake(
            client::sequence()
                .push(client::response().status(429))
                .push(response("files-upload", 202)),
        );
        let sdk = Client::resolve().await.unwrap();
        let files = sdk.files();
        let start = Instant::now();
        let upload = files.upload("reports/sample.pdf", b"pdf\x00");
        futures_util::pin_mut!(upload);
        drive_pending(upload.as_mut()).await;
        http.assert_sent_count(1);
        let epoch = laravel::now().timestamp().as_second();
        let repo = cache::store(STORE).unwrap();
        assert_eq!(repo.get::<i64>(&window(epoch)).await.unwrap(), Some(2));

        app.travel(1.second());
        advance(Duration::from_millis(995)).await;
        assert!(matches!(futures_util::poll!(&mut upload), Poll::Pending));
        http.assert_sent_count(1);
        upload.await.unwrap();
        http.assert_sent_count(2);
        // Tokio's timer can round submillisecond waits up to the next tick.
        assert!((Duration::from_secs(1)..=Duration::from_millis(1052)).contains(&start.elapsed()));
        assert_eq!(repo.get::<i64>(&window(epoch + 1)).await.unwrap(), Some(1));
        let sent = http.sent();
        assert_eq!(sent[0].body(), sent[1].body());
        assert_eq!(
            sent[0].header("content-type"),
            sent[1].header("content-type")
        );
    })
    .await;
}

#[laravel::test]
async fn a_saturated_window_returns_a_local_rate_limit_at_the_pacing_deadline() {
    let app = configure("1")
        .with_envs([("LEXWARE_OFFICE_TIMEOUT", "1")])
        .create();
    app.travel_to(start());
    app.scope(async || {
        tokio::time::pause();
        let second = laravel::now().timestamp().as_second();
        let repo = cache::store(STORE).unwrap();
        assert!(repo.add(&window(second), 1, 2.seconds()).await.unwrap());
        let http = client::fake().prevent_stray_requests();
        let client = Client::resolve().await.unwrap();
        let start = Instant::now();
        let error = client.contacts().get(ID).await.unwrap_err();
        assert!(matches!(error, Error::RateLimited(_)));
        assert_eq!(error.status(), None);
        assert!(error.error().is_empty());
        assert!((Duration::from_secs(1)..=Duration::from_millis(1001)).contains(&start.elapsed()));
        assert_eq!(repo.get::<i64>(&window(second)).await.unwrap(), Some(2));
        http.assert_nothing_sent();
    })
    .await;
}

#[laravel::test]
async fn discards_are_rejected_for_the_default_and_explicit_selection_and_zero_bypasses_cache() {
    let app = configure("2")
        .with_config(|config, _| {
            config
                .cache
                .add_store("drop-counters", StoreConfig::Discard);
            config.cache.default = "drop-counters".into();
        })
        .create();
    app.scope(async || {
        let config = laravel::config::config();
        let mut settings = config.section::<LexwareOfficeConfig>().clone();
        let http = client::fake()
            .with("https://lexware.example/v1/*", response("contacts-get", 200))
            .prevent_stray_requests();
        let manager = cache::manager();
        manager.add_store("runtime-discard", DiscardStore);
        manager.add_store(STORE, DiscardStore);
        for store in [Some("discard"), Some("drop-counters"), Some("runtime-discard"), Some(STORE), None] {
            settings.cache_store = store.map(str::to_owned);
            let error = Client::new(settings.clone()).contacts().get(ID).await.unwrap_err();
            assert!(matches!(error, Error::Configuration(message) if message.contains("atomic increment")));
        }
        http.assert_nothing_sent();

        manager.add_store("drop-counters", MemoryStore::default());
        for selection in [None, Some("drop-counters")] {
            settings.cache_store = selection.map(str::to_owned);
            Client::new(settings.clone()).contacts().get(ID).await.unwrap();
        }
        http.assert_sent_count(2);

        settings.requests_per_second = 0;
        for store in ["discard", "unconfigured"] {
            settings.cache_store = Some(store.to_owned());
            Client::new(settings.clone()).contacts().get(ID).await.unwrap();
        }
        http.assert_sent_count(4);
    }).await;
}

#[laravel::test]
async fn canceling_pacing_wait_sends_no_http_attempt() {
    let app = configure("1").create();
    app.travel_to(start());
    app.scope(async || {
        tokio::time::pause();
        let second = laravel::now().timestamp().as_second();
        let repo = cache::store(STORE).unwrap();
        assert!(repo.add(&window(second), 1, 2.seconds()).await.unwrap());
        let http = client::fake().prevent_stray_requests();
        let sdk = Client::resolve().await.unwrap();
        let contacts = sdk.contacts();
        assert!(
            tokio::time::timeout(Duration::from_millis(500), contacts.get(ID))
                .await
                .is_err()
        );
        app.travel(1.second());
        advance(Duration::from_millis(1055)).await;
        assert_eq!(repo.get::<i64>(&window(second + 1)).await.unwrap(), None);
        http.assert_nothing_sent();
    })
    .await;
}

struct InterruptedCounter {
    memory: MemoryStore,
    delay_first_add: Duration,
    added: AtomicBool,
    evict_before_increment: AtomicBool,
    increments: Arc<Mutex<Vec<String>>>,
}

impl Store for InterruptedCounter {
    async fn get(&self, key: &str) -> laravel::Result<Option<String>> {
        self.memory.get(key).await
    }

    async fn put(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<()> {
        self.memory.put(key, value, ttl).await
    }

    async fn add(&self, key: &str, value: String, ttl: Duration) -> laravel::Result<bool> {
        let added = self.memory.add(key, value, ttl).await?;
        if !self.added.swap(true, Ordering::Relaxed) {
            tokio::time::sleep(self.delay_first_add).await;
        }
        Ok(added)
    }

    async fn increment(&self, key: &str, by: i64) -> laravel::Result<Option<i64>> {
        self.increments.lock().unwrap().push(key.to_owned());
        if self.evict_before_increment.swap(false, Ordering::Relaxed) {
            self.memory.forget(key).await?;
        }
        self.memory.increment(key, by).await
    }

    async fn forget(&self, key: &str) -> laravel::Result<bool> {
        self.memory.forget(key).await
    }

    async fn flush(&self) -> laravel::Result<()> {
        self.memory.flush().await
    }
}

#[laravel::test]
async fn rolls_over_after_add_when_the_old_window_changes_or_expires() {
    tokio::time::pause();
    for delay_ms in [1_100, 2_200] {
        let app = configure("1")
            .with_envs([("LEXWARE_OFFICE_TIMEOUT", "10")])
            .create();
        let initial = start();
        app.travel_to(initial);
        app.scope(async || {
            let increments = Arc::new(Mutex::new(Vec::new()));
            cache::manager().add_store(
                STORE,
                InterruptedCounter {
                    memory: MemoryStore::default(),
                    delay_first_add: Duration::from_millis(delay_ms),
                    added: AtomicBool::new(false),
                    evict_before_increment: AtomicBool::new(false),
                    increments: increments.clone(),
                },
            );
            let repo = cache::store(STORE).unwrap();
            let http = common::fake(client::sequence().push(response("contacts-get", 200)));
            let sdk = Client::resolve().await.unwrap();
            let contacts = sdk.contacts();
            let request = contacts.get(ID);
            futures_util::pin_mut!(request);
            drive_pending(request.as_mut()).await;

            let old = window(initial.as_second());
            assert_eq!(repo.get::<i64>(&old).await.unwrap(), Some(0));
            app.travel(Duration::from_millis(delay_ms));
            request.await.unwrap();
            let new = window(laravel::now().timestamp().as_second());
            assert_eq!(repo.get::<i64>(&new).await.unwrap(), Some(1));
            assert_eq!(*increments.lock().unwrap(), [format!("{PREFIX}{new}")]);
            assert_eq!(
                repo.get::<i64>(&old).await.unwrap(),
                (delay_ms < 2_000).then_some(0)
            );
            app.travel(2.seconds());
            assert_eq!(repo.get::<i64>(&new).await.unwrap(), None);
            http.assert_sent_count(1);
        })
        .await;
    }
}

#[laravel::test]
async fn retries_when_increment_reports_a_missing_counter_in_the_current_second() {
    let app = configure("1").create();
    app.travel_to(start());
    app.scope(async || {
        cache::manager().add_store(
            STORE,
            InterruptedCounter {
                memory: MemoryStore::default(),
                delay_first_add: Duration::ZERO,
                added: AtomicBool::new(false),
                evict_before_increment: AtomicBool::new(true),
                increments: Arc::default(),
            },
        );
        let http = common::fake(client::sequence().push(response("contacts-get", 200)));
        let sdk = Client::resolve().await.unwrap();
        sdk.contacts().get(ID).await.unwrap();

        let repo = cache::store(STORE).unwrap();
        let key = window(laravel::now().timestamp().as_second());
        assert_eq!(repo.get::<i64>(&key).await.unwrap(), Some(1));
        app.travel(2.seconds());
        assert_eq!(repo.get::<i64>(&key).await.unwrap(), None);
        http.assert_sent_count(1);
    })
    .await;
}

#[laravel::test]
async fn deadline_during_add_prevents_further_cache_operations_and_http() {
    let app = configure("1")
        .with_envs([("LEXWARE_OFFICE_TIMEOUT", "1")])
        .create();
    app.travel_to(start());
    app.scope(async || {
        tokio::time::pause();
        let increments = Arc::new(Mutex::new(Vec::new()));
        cache::manager().add_store(
            STORE,
            InterruptedCounter {
                memory: MemoryStore::default(),
                delay_first_add: Duration::from_millis(2_200),
                added: AtomicBool::new(false),
                evict_before_increment: AtomicBool::new(false),
                increments: increments.clone(),
            },
        );
        let http = client::fake().prevent_stray_requests();
        let sdk = Client::resolve().await.unwrap();
        let error = sdk.contacts().get(ID).await.unwrap_err();
        assert!(matches!(error, Error::RateLimited(_)));
        assert_eq!(error.status(), None);
        assert!(increments.lock().unwrap().is_empty());
        http.assert_nothing_sent();
    })
    .await;
}
