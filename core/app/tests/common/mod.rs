//! What the tests of the family share: a real relay on a local port and phones that join. Synthetic data only.
#![allow(dead_code, clippy::unwrap_used)]

use std::{
    fs,
    net::TcpListener,
    path::{Path, PathBuf},
    thread,
};

use regia_app::{App, FamilyStatus};
use time::{OffsetDateTime, UtcOffset};

pub const KEY: &str = "test-create-key-0123456789";

pub fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("regia-family-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// Starts a relay; returns its URL and database path.
pub fn relay(name: &str) -> (String, PathBuf) {
    let db = dir(name).join("relay.db");
    (serve(&db), db)
}

/// Starts a relay over the database at `db`; returns its URL.
pub fn serve(db: &Path) -> String {
    serve_app(regia_relay::app(db, KEY).unwrap())
}

pub fn serve_app(app: axum::Router) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    thread::spawn(move || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let listener = tokio::net::TcpListener::from_std(listener).unwrap();
                axum::serve(listener, app).await.unwrap();
            });
    });
    url
}

pub fn now() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_765_350_000)
        .unwrap()
        .to_offset(UtcOffset::from_hms(1, 0, 0).unwrap())
}

pub fn status(app: &App) -> FamilyStatus {
    app.family().unwrap().unwrap()
}

/// Admin invites, the newcomer joins, the admin compares the code and approves.
pub fn join(admin: &App, newcomer: &App, name: &str) {
    let invite = admin.invite().unwrap();
    let code = newcomer.join_family(&invite).unwrap();
    assert!(newcomer.sync(now()).unwrap().waiting);
    let pending = admin.pending_members().unwrap();
    assert_eq!(pending.len(), 1, "{pending:?}");
    assert_eq!(pending[0].code, code);
    admin
        .approve_member(&pending[0].device, name, now())
        .unwrap();
    assert!(!newcomer.sync(now()).unwrap().waiting);
}

pub fn person(app: &App, name: &str) -> String {
    status(app)
        .members
        .into_iter()
        .find(|m| m.name == name)
        .unwrap()
        .person
}
