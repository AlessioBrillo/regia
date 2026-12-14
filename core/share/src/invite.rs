//! Joining: the invite code, the authenticated join request and the code two people compare.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64URL};
use hmac::{Hmac, KeyInit, Mac};
use regia_domain::{CircleId, DeviceId, PrincipalId};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ShareError;

const PREFIX: &str = "regia1.";

/// What the admin sends to the person who joins, with the phone's share sheet. It is single use and expires.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Invite {
    /// Relay base URL.
    pub relay: String,
    /// The family circle.
    pub circle: CircleId,
    /// Lets this device register on the relay, once.
    pub relay_secret: String,
    /// Authenticates the join request end to end; never sent to the relay.
    pub pairing_secret: String,
    /// The admin's verification key: membership is only believed when it carries this signature.
    pub admin: String,
}

impl Invite {
    /// The text to share.
    #[must_use]
    pub fn encode(&self) -> String {
        format!(
            "{PREFIX}{}",
            B64URL.encode(serde_json::to_vec(self).unwrap_or_default())
        )
    }

    /// Reads a pasted code; text around it added by a messaging app is ignored.
    ///
    /// # Errors
    ///
    /// [`ShareError::Invalid`] when no readable code is in `text`.
    pub fn decode(text: &str) -> Result<Self, ShareError> {
        let bad = ShareError::Invalid("invite code");
        let start = text.find(PREFIX).ok_or_else(|| bad.clone())?;
        let code: String = text[start + PREFIX.len()..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        let json = B64URL.decode(code).map_err(|_| bad.clone())?;
        serde_json::from_slice(&json).map_err(|_| bad)
    }
}

/// What a joining device leaves on the relay for the admin. It carries no name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinRequest {
    /// The joining device.
    pub device: DeviceId,
    /// Its owner's principal id (random, opaque).
    pub principal: PrincipalId,
    /// Its `age` recipient.
    pub recipient: String,
    /// Its verification key.
    pub verifier: String,
    /// HMAC of the fields above under the pairing secret.
    pub tag: String,
}

impl JoinRequest {
    /// A request authenticated with the invite's pairing secret.
    #[must_use]
    pub fn new(
        pairing_secret: &str,
        device: DeviceId,
        principal: PrincipalId,
        recipient: String,
        verifier: String,
    ) -> Self {
        let mut request = Self {
            device,
            principal,
            recipient,
            verifier,
            tag: String::new(),
        };
        request.tag = B64URL.encode(request.mac(pairing_secret).finalize().into_bytes());
        request
    }

    /// Whether the request was made by someone holding the pairing secret, with exactly these fields.
    #[must_use]
    pub fn authentic(&self, pairing_secret: &str) -> bool {
        B64URL
            .decode(&self.tag)
            .is_ok_and(|tag| self.mac(pairing_secret).verify_slice(&tag).is_ok())
    }

    fn mac(&self, pairing_secret: &str) -> Hmac<Sha256> {
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(pairing_secret.as_bytes())
            .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
        for field in [
            &self.device.to_string(),
            &self.principal.to_string(),
            &self.recipient,
            &self.verifier,
        ] {
            mac.update(field.as_bytes());
            mac.update(b"\n");
        }
        mac
    }
}

/// Eight digits, the same on both phones: the newcomer reads them, the admin compares. It exposes an
/// intercepted invite, whose holder has other keys.
#[must_use]
pub fn verification_code(recipient: &str, verifier: &str) -> String {
    let hash = Sha256::digest(format!("{verifier}\n{recipient}"));
    let mut head = [0u8; 8];
    head.copy_from_slice(&hash[..8]);
    let n = u64::from_be_bytes(head) % 100_000_000;
    format!("{:04} {:04}", n / 10_000, n % 10_000)
}

pub(crate) fn random_bytes() -> Result<[u8; 32], ShareError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| ShareError::Invalid("random source"))?;
    Ok(bytes)
}

/// A fresh 256-bit secret as text.
///
/// # Errors
///
/// [`ShareError::Invalid`] when the operating system has no randomness.
pub fn random_secret() -> Result<String, ShareError> {
    random_bytes().map(|b| B64URL.encode(b))
}

/// What the relay stores instead of a secret or token.
#[must_use]
pub fn secret_hash(secret: &str) -> String {
    B64URL.encode(Sha256::digest(secret.as_bytes()))
}
