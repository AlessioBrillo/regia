//! The HTTP client of the relay (`backend/relay`).

use std::time::Duration;

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use regia_domain::{CircleId, DeviceId};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{JoinRequest, ShareError};

/// One sealed operation as the relay returns it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sealed {
    /// Relay order.
    pub seq: u64,
    /// The device whose token sent it.
    pub sender: DeviceId,
    /// Ciphertext, base64.
    pub blob: String,
}

impl Sealed {
    /// The ciphertext.
    ///
    /// # Errors
    ///
    /// [`ShareError::Refused`] when it is not base64.
    pub fn bytes(&self) -> Result<Vec<u8>, ShareError> {
        B64.decode(&self.blob).map_err(|_| ShareError::Refused)
    }
}

/// A page of operations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pulled {
    /// The current membership epoch.
    pub epoch: u64,
    /// Operations after the cursor, oldest first; empty when there are no more.
    pub ops: Vec<Sealed>,
    /// The device that last changed the membership.
    #[serde(default)]
    pub changed_by: Option<DeviceId>,
}

/// An approved device, as the relay knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Active {
    /// The device.
    pub device: DeviceId,
    /// It may change the membership.
    pub admin: bool,
}

/// A device waiting for approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pending {
    /// What it claims; check it with [`JoinRequest::authentic`].
    pub request: JoinRequest,
}

#[derive(Deserialize)]
struct Token {
    token: String,
}

#[derive(Deserialize)]
struct Epoch {
    epoch: u64,
}

#[derive(Deserialize)]
struct Seq {
    seq: u64,
}

/// A connection to the relay for one circle.
#[derive(Clone)]
pub struct Relay {
    agent: ureq::Agent,
    base: String,
    circle: CircleId,
    token: String,
}

impl Relay {
    /// A client for `base` (`https://…`; plain `http://` only for the local host, in tests) and `circle`,
    /// authenticated with `token` (empty before joining).
    ///
    /// # Errors
    ///
    /// [`ShareError::Invalid`] for any other address.
    pub fn new(base: &str, circle: CircleId, token: &str) -> Result<Self, ShareError> {
        let base = base.trim().trim_end_matches('/').to_owned();
        if !(base.starts_with("https://") || base.starts_with("http://127.0.0.1:")) {
            return Err(ShareError::Invalid("relay address (https required)"));
        }
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .build()
            .into();
        Ok(Self {
            agent,
            base,
            circle,
            token: token.to_owned(),
        })
    }

    /// The same circle with a device token.
    #[must_use]
    pub fn with_token(mut self, token: &str) -> Self {
        token.clone_into(&mut self.token);
        self
    }

    /// Creates the circle with this device as admin. `create_key` is the relay operator's.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn create(&self, create_key: &str, device: DeviceId) -> Result<String, ShareError> {
        let res = self
            .agent
            .post(format!("{}/v1/circles", self.base))
            .header("authorization", format!("Bearer {create_key}"))
            .send_json(json!({ "circle": self.circle, "device": device }));
        read::<Token>(res).map(|t| t.token)
    }

    /// Admin: registers an invite by the hash of its relay secret.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn invite(&self, secret_hash: &str) -> Result<(), ShareError> {
        self.post::<Value>("invites", &json!({ "secret_hash": secret_hash }))
            .map(|_| ())
    }

    /// Joining device: trades the invite's relay secret for a token; the device stays pending until approved.
    ///
    /// # Errors
    ///
    /// [`ShareError::Removed`] for a used or expired invite, or another [`ShareError`].
    pub fn join(&self, relay_secret: &str, request: &JoinRequest) -> Result<String, ShareError> {
        self.post::<Token>(
            "devices",
            &json!({ "secret": relay_secret, "request": request }),
        )
        .map(|t| t.token)
    }

    /// Admin: devices waiting for approval.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn pending(&self) -> Result<Vec<Pending>, ShareError> {
        self.get("pending")
    }

    /// Admin: the approved devices.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn devices(&self) -> Result<Vec<Active>, ShareError> {
        self.get("devices")
    }

    /// Admin: approves a pending device, if the membership is still that of `epoch`. Returns the new epoch.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn activate(&self, device: DeviceId, epoch: u64) -> Result<u64, ShareError> {
        self.post::<Epoch>(
            &format!("devices/{device}/activate?epoch={epoch}"),
            &json!({}),
        )
        .map(|e| e.epoch)
    }

    /// Admin: lets another device manage the circle, or no longer. Returns the new epoch.
    ///
    /// # Errors
    ///
    /// [`ShareError::Stale`] when the membership changed, or another [`ShareError`].
    pub fn manage(&self, device: DeviceId, admin: bool, epoch: u64) -> Result<u64, ShareError> {
        self.post::<Epoch>(
            &format!("devices/{device}/admin?epoch={epoch}"),
            &json!({ "admin": admin }),
        )
        .map(|e| e.epoch)
    }

    /// Admin: what came before `seq` is in the snapshot after it, and is deleted once everyone has read past it.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn prune(&self, seq: u64) -> Result<(), ShareError> {
        self.post::<Value>("prune", &json!({ "before": seq }))
            .map(|_| ())
    }

    /// Admin: removes another device, if the membership is still that of `epoch`. Its token stops working. Returns the
    /// new epoch.
    ///
    /// # Errors
    ///
    /// [`ShareError`] when the relay refuses or cannot be reached.
    pub fn remove(&self, device: DeviceId, epoch: u64) -> Result<u64, ShareError> {
        let res = self
            .agent
            .delete(self.url(&format!("devices/{device}?epoch={epoch}")))
            .header("authorization", self.bearer())
            .call();
        read::<Epoch>(res).map(|e| e.epoch)
    }

    /// Admin: deletes the circle and everything the relay has about it.
    ///
    /// # Errors
    ///
    /// [`ShareError::Removed`] when it is already gone, or another [`ShareError`].
    pub fn delete(&self) -> Result<(), ShareError> {
        let res = self
            .agent
            .delete(format!("{}/v1/circles/{}", self.base, self.circle))
            .header("authorization", self.bearer())
            .call();
        read::<Value>(res).map(|_| ())
    }

    /// Operations after `after`.
    ///
    /// # Errors
    ///
    /// [`ShareError::Removed`], [`ShareError::NotApproved`] or [`ShareError::Network`].
    pub fn pull(&self, after: u64) -> Result<Pulled, ShareError> {
        self.get(&format!("ops?after={after}"))
    }

    /// Sends one sealed operation, sealed for the membership of `epoch`.
    ///
    /// # Errors
    ///
    /// [`ShareError::Stale`] when the membership changed, or as [`Self::pull`].
    pub fn push(&self, epoch: u64, sealed: &[u8]) -> Result<u64, ShareError> {
        self.post::<Seq>(
            "ops",
            &json!({ "epoch": epoch, "blob": B64.encode(sealed) }),
        )
        .map(|s| s.seq)
    }

    fn url(&self, path: &str) -> String {
        format!("{}/v1/circles/{}/{path}", self.base, self.circle)
    }

    fn bearer(&self) -> String {
        format!("Bearer {}", self.token)
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T, ShareError> {
        let res = self
            .agent
            .post(self.url(path))
            .header("authorization", self.bearer())
            .send_json(body);
        read(res)
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ShareError> {
        let res = self
            .agent
            .get(self.url(path))
            .header("authorization", self.bearer())
            .call();
        read(res)
    }
}

fn read<T: DeserializeOwned>(
    res: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
) -> Result<T, ShareError> {
    let mut res = res.map_err(|e| ShareError::Network(e.to_string()))?;
    match res.status().as_u16() {
        200 => res
            .body_mut()
            .with_config()
            .limit(128 * 1024 * 1024)
            .read_json()
            .map_err(|e| ShareError::Network(e.to_string())),
        401 => Err(ShareError::Removed),
        403 => Err(ShareError::NotApproved),
        409 => Err(ShareError::Stale),
        s => Err(ShareError::Network(format!("status {s}"))),
    }
}
