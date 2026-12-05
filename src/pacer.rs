use std::time::Duration;

use laravel::{cache, str::uuid};
use tokio::time::{Instant, sleep, timeout_at};

use crate::error::{HttpFailure, LexwareOfficeException as Error, Result};

const COUNTER_TTL: Duration = Duration::from_secs(2);

pub(crate) async fn acquire(
    key_prefix: &str,
    store: Option<&str>,
    rate: u64,
    timeout: Duration,
) -> Result<()> {
    if rate == 0 {
        return Ok(());
    }

    let deadline = Instant::now() + timeout;
    let manager = cache::manager();
    check_deadline(deadline)?;
    let name = store.unwrap_or_else(|| manager.default_store_name());
    let store = manager.store(name).map_err(cache_error)?;

    timeout_at(deadline, async {
        loop {
            let second = laravel::now().timestamp().as_second();
            let key = format!("{key_prefix}:{second}");
            check_deadline(deadline)?;
            store.add(&key, 0, COUNTER_TTL).await.map_err(cache_error)?;

            if laravel::now().timestamp().as_second() != second {
                continue;
            }

            // The framework increment preserves the TTL and never creates a missing key.
            check_deadline(deadline)?;
            let count = store.increment(&key, 1).await.map_err(cache_error)?;
            check_deadline(deadline)?;
            if laravel::now().timestamp().as_second() != second {
                continue;
            }
            let Some(count) = count else {
                check_store(&store, key_prefix, deadline).await?;
                continue;
            };
            if count <= 0 {
                return Err(Error::Cache(
                    "Unable to increment the Lexware Office pacing counter.".into(),
                ));
            }
            if count as u64 <= rate {
                return Ok(());
            }

            let next_window = (second + 1) * 1_000_000;
            let jitter = rand::random_range(0..=50_000);
            let now = laravel::now().timestamp().as_microsecond();
            let micros = u64::try_from(next_window + jitter - now).unwrap_or_default();
            sleep(Duration::from_micros(micros)).await;
        }
    })
    .await
    .unwrap_or_else(|_| Err(pacing_timeout()))
}

async fn check_store(store: &cache::Repository, key_prefix: &str, deadline: Instant) -> Result<()> {
    // The repository hides the driver's type, and an application may replace a named
    // store at runtime. A fresh key distinguishes a discard store from a vanished counter.
    let probe = format!("{key_prefix}:probe:{}", uuid());
    let second = laravel::now().timestamp().as_second();
    check_deadline(deadline)?;
    let started = Instant::now();
    let added = store
        .add(&probe, 0, COUNTER_TTL)
        .await
        .map_err(cache_error)?;
    check_deadline(deadline)?;
    if added {
        let count = store.increment(&probe, 1).await.map_err(cache_error)?;
        check_deadline(deadline)?;
        if count == Some(1)
            || started.elapsed() >= COUNTER_TTL
            || laravel::now().timestamp().as_second() != second
        {
            return Ok(());
        }
    }
    Err(Error::Configuration(
        "Lexware Office pacing requires a stateful cache with shared atomic increment.".into(),
    ))
}

fn check_deadline(deadline: Instant) -> Result<()> {
    if Instant::now() >= deadline {
        return Err(pacing_timeout());
    }
    Ok(())
}

fn cache_error(error: laravel::Error) -> Error {
    Error::Cache(error.into())
}

fn pacing_timeout() -> Error {
    Error::RateLimited(HttpFailure {
        status: None,
        message: "Timed out waiting for the local rate limit.".into(),
        error: serde_json::Map::new(),
    })
}
