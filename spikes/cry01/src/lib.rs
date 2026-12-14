//! CRY-01 reduced run: the smallest model of the MVP-3 candidate (alternative B). Every operation is signed with
//! the author's Ed25519 key, then encrypted with `age` to the devices that are members at that moment. The relay
//! only checks that the sender is a member and keeps ciphertext in order. No cryptographic primitive is written here.

use std::{collections::BTreeMap, io, str::FromStr};

use age::{pq, secrecy::ExposeSecret};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One member device.
pub struct Device {
    /// Name, standing for the device id.
    pub name: String,
    dec: pq::Identity,
    sig: SigningKey,
}

/// What others know about a device.
#[derive(Clone)]
pub struct Public {
    /// Device id.
    pub name: String,
    /// `age` recipient.
    pub recipient: pq::Recipient,
    /// Signature verification key.
    pub verifier: VerifyingKey,
}

#[derive(Serialize, Deserialize)]
struct Signed {
    author: String,
    body: String,
    sig: Vec<u8>,
}

impl Device {
    /// A device with fresh keys.
    ///
    /// # Panics
    ///
    /// When the operating system has no randomness.
    #[must_use]
    pub fn new(name: &str) -> Self {
        let mut seed = [0u8; 32];
        #[allow(clippy::expect_used)]
        getrandom::fill(&mut seed).expect("os randomness");
        Self {
            name: name.to_owned(),
            dec: pq::Identity::generate(),
            sig: SigningKey::from_bytes(&seed),
        }
    }

    /// The public half.
    #[must_use]
    pub fn public(&self) -> Public {
        Public {
            name: self.name.clone(),
            recipient: self.dec.to_public(),
            verifier: self.sig.verifying_key(),
        }
    }

    /// The private decryption key as text, standing for what a backup would have to carry (K-09, K-10).
    #[must_use]
    pub fn export_secret(&self) -> String {
        self.dec.to_string().expose_secret().to_owned()
    }

    /// Rebuilds the decryption half from a backup of [`Self::export_secret`].
    ///
    /// # Errors
    ///
    /// When the text is not an `age` identity.
    pub fn restore(name: &str, secret: &str) -> Result<Self, &'static str> {
        let mut device = Self::new(name);
        device.dec = pq::Identity::from_str(secret)?;
        Ok(device)
    }

    /// Signs `body` and encrypts it to `members`.
    ///
    /// # Errors
    ///
    /// When there is no recipient or encryption fails.
    pub fn seal(&self, body: &str, members: &[Public]) -> io::Result<Vec<u8>> {
        let signed = Signed {
            author: self.name.clone(),
            body: body.to_owned(),
            sig: self.sig.sign(body.as_bytes()).to_bytes().to_vec(),
        };
        let plain = serde_json::to_vec(&signed)?;
        let enc = age::Encryptor::with_recipients(
            members.iter().map(|m| &m.recipient as &dyn age::Recipient),
        )
        .map_err(io::Error::other)?;
        let mut out = vec![];
        let mut w = enc.wrap_output(&mut out)?;
        io::Write::write_all(&mut w, &plain)?;
        w.finish()?;
        Ok(out)
    }

    /// Decrypts and verifies against the known members. `None` means refused: not for us, unknown author or bad
    /// signature (policy errors are deny).
    #[must_use]
    pub fn open(&self, sealed: &[u8], members: &[Public]) -> Option<(String, String)> {
        let dec = age::Decryptor::new(sealed).ok()?;
        let mut r = dec
            .decrypt(std::iter::once(&self.dec as &dyn age::Identity))
            .ok()?;
        let mut plain = vec![];
        io::Read::read_to_end(&mut r, &mut plain).ok()?;
        let signed: Signed = serde_json::from_slice(&plain).ok()?;
        let author = members.iter().find(|m| m.name == signed.author)?;
        let sig = Signature::from_slice(&signed.sig).ok()?;
        author
            .verifier
            .verify_strict(signed.body.as_bytes(), &sig)
            .ok()?;
        Some((signed.author, signed.body))
    }
}

/// The blind relay: ordered ciphertext, members only.
#[derive(Default)]
pub struct Relay {
    members: BTreeMap<String, Public>,
    /// Stored operations: sender and ciphertext.
    pub log: Vec<(String, Vec<u8>)>,
}

impl Relay {
    /// Adds a member device.
    pub fn add(&mut self, device: Public) {
        self.members.insert(device.name.clone(), device);
    }

    /// Removes a member device; its later requests are refused.
    pub fn remove(&mut self, name: &str) {
        self.members.remove(name);
    }

    /// Current members.
    #[must_use]
    pub fn members(&self) -> Vec<Public> {
        self.members.values().cloned().collect()
    }

    /// Accepts an operation from a member.
    pub fn push(&mut self, sender: &str, sealed: Vec<u8>) -> bool {
        let member = self.members.contains_key(sender);
        if member {
            self.log.push((sender.to_owned(), sealed));
        }
        member
    }

    /// Operations after `after`, for a member; `None` for anyone else.
    #[must_use]
    pub fn pull(&self, sender: &str, after: usize) -> Option<&[(String, Vec<u8>)]> {
        self.members
            .contains_key(sender)
            .then(|| &self.log[after.min(self.log.len())..])
    }
}

/// K-02: a join request is authenticated with the pairing secret carried by the invite code, which the relay never
/// sees. A relay cannot forge one; someone who intercepts the invite can, which the verification code catches.
#[must_use]
pub fn join_tag(pairing_secret: &[u8], device: &Public) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(pairing_secret)
        .unwrap_or_else(|_| unreachable!("HMAC takes any key length"));
    mac.update(&key_bytes(device));
    mac.finalize().into_bytes().to_vec()
}

/// Checks a join request's tag in constant time.
#[must_use]
pub fn join_ok(pairing_secret: &[u8], device: &Public, tag: &[u8]) -> bool {
    <Hmac<Sha256> as KeyInit>::new_from_slice(pairing_secret).is_ok_and(|mut mac| {
        mac.update(&key_bytes(device));
        mac.verify_slice(tag).is_ok()
    })
}

/// Eight digits the newcomer reads aloud and the admin compares.
#[must_use]
pub fn verification_code(device: &Public) -> String {
    let hash = Sha256::digest(key_bytes(device));
    let mut head = [0u8; 8];
    head.copy_from_slice(&hash[..8]);
    format!("{:08}", u64::from_be_bytes(head) % 100_000_000)
}

fn key_bytes(device: &Public) -> Vec<u8> {
    let mut out = device.verifier.to_bytes().to_vec();
    out.extend_from_slice(device.recipient.to_string().as_bytes());
    out
}
