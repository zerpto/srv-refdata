use std::path::Path;

use loco_rs::{
    config::{CacheConfig, Config},
    environment::Environment,
};
use serial_test::serial;
use zerpto_core::settings::CoreSettings;

/// The variables `config/production.yaml` requires.
const VARS: [(&str, &str); 6] = [
    ("DATABASE_URL", "postgres://user:pass@localhost/service"),
    ("JWT_SECRET", "test-secret"),
    ("HOST", "https://api.example.com"),
    ("REDIS_URL", "redis://127.0.0.1:6379"),
    ("NATS_URL", "nats://127.0.0.1:4222"),
    ("WEB_APP_URL", "https://app.example.com"),
];

/// Puts environment variables back when dropped, even if the test panics.
struct Restore(Vec<(&'static str, Option<String>)>);

impl Drop for Restore {
    fn drop(&mut self) {
        for (name, value) in &self.0 {
            match value {
                Some(value) => std::env::set_var(name, value),
                None => std::env::remove_var(name),
            }
        }
    }
}

/// `config/production.yaml` parses and has every block the app needs.
///
/// Production config is only read on the server, so without this a missing
/// or misspelled key is first found as a crash after a deploy.
#[test]
#[serial]
fn production_config_is_complete() {
    let _restore = Restore(
        VARS.iter()
            .map(|(name, _)| (*name, std::env::var(name).ok()))
            .collect(),
    );
    for (name, value) in VARS {
        std::env::set_var(name, value);
    }

    let config = Config::from_folder(&Environment::Production, Path::new("config"))
        .expect("config/production.yaml should load");

    assert!(
        matches!(config.cache, CacheConfig::Redis(_)),
        "idempotency keys need a shared cache in production, got {:?}",
        config.cache
    );
    assert!(config.queue.is_some(), "workers need a queue in production");

    let settings: CoreSettings = config.settings().expect("`settings:` block");
    assert!(settings.events.enabled, "events are on in production");

    assert!(config.scheduler.is_some(), "scheduler block");

    let cors = config
        .server
        .middlewares
        .cors
        .as_ref()
        .expect("`server.middlewares.cors` block");
    assert!(cors.enable, "CORS must be enabled");
    assert_eq!(cors.allow_origins, ["https://app.example.com"]);
}
