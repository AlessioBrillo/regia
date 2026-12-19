//! The keys of one device.

use std::str::FromStr;

use age::{pq, secrecy::ExposeSecret};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::SigningKey;
use serde::{Deserialize, Serialize};

use crate::ShareError;

/// Decryption and signing keys of this device. Stored in the app's private directory only
/// (`ponytail:` not the platform keystore; move there when the trial is reopened, R-24).
#[derive(Clone)]
pub struct DeviceKeys {
    pub(crate) open: pq::Identity,
    pub(crate) sign: SigningKey,
}

/// The stored form.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Secret {
    open: String,
    sign: String,
}

impl DeviceKeys {
    /// Fresh keys.
    ///
    /// # Errors
    ///
    /// [`ShareError::Invalid`] when the operating system has no randomness.
    pub fn generate() -> Result<Self, ShareError> {
        Ok(Self {
            open: pq::Identity::generate(),
            sign: SigningKey::from_bytes(&crate::invite::random_bytes()?),
        })
    }

    /// The `age` recipient others seal to.
    #[must_use]
    pub fn recipient(&self) -> String {
        self.open.to_public().to_string()
    }

    /// The signature verification key, base64.
    #[must_use]
    pub fn verifier(&self) -> String {
        B64.encode(self.sign.verifying_key().to_bytes())
    }

    /// The private keys as text, for the device's own store.
    #[must_use]
    pub fn to_secret(&self) -> String {
        let secret = Secret {
            open: self.open.to_string().expose_secret().to_owned(),
            sign: B64.encode(self.sign.to_bytes()),
        };
        serde_json::to_string(&secret).unwrap_or_default()
    }

    /// Reads [`Self::to_secret`].
    ///
    /// # Errors
    ///
    /// [`ShareError::Invalid`] when the text is not a stored key pair.
    pub fn from_secret(text: &str) -> Result<Self, ShareError> {
        let bad = ShareError::Invalid("device key");
        let secret: Secret = serde_json::from_str(text).map_err(|_| bad.clone())?;
        let sign: [u8; 32] = B64
            .decode(secret.sign)
            .ok()
            .and_then(|b| b.try_into().ok())
            .ok_or_else(|| bad.clone())?;
        Ok(Self {
            open: pq::Identity::from_str(&secret.open).map_err(|_| bad)?,
            sign: SigningKey::from_bytes(&sign),
        })
    }
}
