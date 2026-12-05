use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::Method;

use crate::{Client, LexwareOfficeConfig, LexwareOfficeException, webhooks};

/// Registers the configuration and the client singleton. Enables webhook routes when configured.
pub struct LexwareOfficeServiceProvider;

impl ServiceProvider for LexwareOfficeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        match LexwareOfficeConfig::from_env(env) {
            Ok(settings) => {
                config.set(settings);
            }
            Err(error) => {
                let defaults = LexwareOfficeConfig::from_env(&Env::default())
                    .expect("Lexware Office defaults must be valid");
                config.set(defaults).set(ConfigLoadError(error.to_string()));
            }
        }
    }

    fn register(&self, app: &mut Registrar) {
        if app.config().get::<ConfigLoadError>().is_some() {
            return;
        }
        let config = app.config().section::<LexwareOfficeConfig>();
        if config.webhook_enabled {
            let path = if config.webhook_path.trim().is_empty() {
                "webhooks/lexware-office".to_owned()
            } else {
                config.webhook_path.clone()
            };
            app.routing().routes(move |route| {
                route.on(&[Method::HEAD], &path, webhooks::probe);
                route.post(&path, webhooks::receive);
            });
        }
        app.singleton(async |app| {
            Ok(Client::new(
                app.config().section::<LexwareOfficeConfig>().clone(),
            ))
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        if let Some(error) = app.config().get::<ConfigLoadError>() {
            return Err(LexwareOfficeException::Configuration(error.0.clone()).into());
        }
        app.config().section::<LexwareOfficeConfig>().gateway()?;
        Ok(())
    }
}

struct ConfigLoadError(String);
