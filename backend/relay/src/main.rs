//! `regia-relay`: configuration from the environment, TLS from the reverse proxy in front of it.

use std::{env, error::Error, path::Path};

/// `REGIA_RELAY_CREATE_KEY` (required, at least 20 characters), `REGIA_RELAY_DB` (default `relay.db`),
/// `REGIA_RELAY_LISTEN` (default `127.0.0.1:8787`).
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let key = env::var("REGIA_RELAY_CREATE_KEY").unwrap_or_default();
    if key.len() < 20 {
        return Err(
            "set REGIA_RELAY_CREATE_KEY to a random string of at least 20 characters".into(),
        );
    }
    let db = env::var("REGIA_RELAY_DB").unwrap_or_else(|_| "relay.db".to_owned());
    let listen = env::var("REGIA_RELAY_LISTEN").unwrap_or_else(|_| "127.0.0.1:8787".to_owned());
    let app = regia_relay::app(Path::new(&db), &key)?;
    let listener = tokio::net::TcpListener::bind(&listen).await?;
    eprintln!("regia-relay listening on {listen}");
    axum::serve(listener, app).await?;
    Ok(())
}
