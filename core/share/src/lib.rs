//! The family circle protocol (MVP-3, ADR-003 and ADR-004 trials).
//!
//! A shared change travels as an [`Op`]: signed with the author's Ed25519 device key, then sealed with `age`
//! post-quantum recipients to the members of the [`Roster`] at that moment. The relay orders ciphertext and checks
//! membership; it can read nothing. No primitive is implemented here: `age`, `ed25519-dalek`, `hmac` and `sha2`.
//!
//! What the relay can still do is delay, drop, reorder or replay (R-23). Replays are caught by [`Op::id`].

mod client;
mod invite;
mod keys;
pub mod recovery;
mod wire;

pub use client::{Active, Pending, Pulled, Relay, Sealed};
pub use invite::{Invite, JoinRequest, random_secret, secret_hash, verification_code};
pub use keys::DeviceKeys;
pub use wire::{
    Body, Change, Member, Op, PROTOCOL, Roster, ShareEvent, ShareEventKind, open, seal,
};

/// Why the protocol refused something. Every refusal is a deny: nothing is applied.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ShareError {
    /// The invite code or a key is not readable.
    #[error("not a valid {0}")]
    Invalid(&'static str),
    /// An operation is not for this device, not from a member, or its signature does not verify.
    #[error("operation refused")]
    Refused,
    /// A member's newer app wrote this operation: it must wait for an update of this one, never be skipped.
    #[error("written by a newer version of the app")]
    Newer,
    /// The relay no longer knows this device.
    #[error("this device is not a member of the family anymore")]
    Removed,
    /// The relay knows this device but the admin has not approved it yet.
    #[error("waiting for the family admin to approve this device")]
    NotApproved,
    /// The membership changed between reading and sending; pull again.
    #[error("the family changed; sync again")]
    Stale,
    /// The relay could not be reached or answered something unexpected.
    #[error("relay: {0}")]
    Network(String),
}
