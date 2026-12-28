//! Operations: what is signed, sealed and applied.

use std::{io, str::FromStr};

use age::pq;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::{Signature, Signer, VerifyingKey};
use regia_domain::{CircleId, DeviceId, Envelope, ObjectId, PersonId, PrincipalId, Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DeviceKeys, ShareError};

/// The format of an [`Op`]. Raise it with every change an older app cannot read: older apps then stop and ask for an
/// update instead of losing the operation.
pub const PROTOCOL: u32 = 3;

/// Largest plaintext an operation may expand to (a snapshot chunk is far below this).
const MAX_PLAIN: u64 = 4 * 1024 * 1024;

/// One device of one person in the family.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    /// The device.
    pub device: DeviceId,
    /// Who acts, in audit records.
    pub principal: PrincipalId,
    /// Who reminders are assigned to; kept when the person changes phone.
    pub person: PersonId,
    /// The name the admin gave.
    pub name: String,
    /// `age` recipient.
    pub recipient: String,
    /// Signature verification key.
    pub verifier: String,
    /// It manages the family: its member lists and snapshots are believed.
    #[serde(default)]
    pub admin: bool,
}

/// Who is in the family. Only the admin signs it; `version` is the relay's membership epoch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roster {
    /// Grows with every membership change; an older roster is never applied.
    pub version: u64,
    /// Current members, the admin included.
    pub members: Vec<Member>,
}

/// What a person did that others need to know, for the audit and the habit rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareEventKind {
    /// Added to the list.
    Added,
    /// Bought.
    Bought,
    /// A proposal was skipped.
    Skipped,
    /// Marked done.
    Completed,
    /// Discarded.
    Cancelled,
    /// A due date was confirmed or assigned.
    Confirmed,
}

/// One past action on a shared object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareEvent {
    /// What happened.
    pub kind: ShareEventKind,
    /// When.
    pub at: Timestamp,
    /// Who did it.
    pub actor: PrincipalId,
}

/// A new state of one shared task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    /// The task.
    pub task: Envelope,
    /// Its sources (AR-06); metadata only.
    pub sources: Vec<Envelope>,
    /// Whether it belongs to the shopping list (each device has its own "Spesa" area id).
    pub list_item: bool,
    /// The relay sequence of the last state the author had seen; 0 for a new object.
    pub base: u64,
    /// What happened, if anything worth recording did.
    pub events: Vec<ShareEvent>,
}

/// What an operation carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Body {
    /// The membership, from a manager.
    Roster(Roster),
    /// Changes made by a member.
    Changes {
        /// The changes.
        changes: Vec<Change>,
    },
    /// The shared state, from a manager, for devices that lack it. Applied where it is newer than what they have seen.
    Snapshot {
        /// The state.
        changes: Vec<Change>,
        /// What was deleted for good.
        #[serde(default)]
        gone: Vec<ObjectId>,
    },
}

/// A signed operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Op {
    /// The [`PROTOCOL`] of the app that wrote it; 0 before versions existed.
    #[serde(default)]
    pub version: u32,
    /// Unique; a replayed operation is ignored.
    pub id: Uuid,
    /// The family it belongs to.
    pub circle: CircleId,
    /// The device that signed it.
    pub author: DeviceId,
    /// What it does.
    pub body: Body,
}

/// What every version of an operation says, so that a newer one is recognised without reading the rest.
#[derive(Deserialize)]
struct Preamble {
    #[serde(default)]
    version: u32,
    circle: CircleId,
    author: DeviceId,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Signed {
    op: String,
    sig: String,
}

/// Signs `op` and seals it to `members`.
///
/// # Errors
///
/// [`ShareError::Invalid`] when there is no member or a recipient is not readable.
pub fn seal(keys: &DeviceKeys, op: &Op, members: &[Member]) -> Result<Vec<u8>, ShareError> {
    let bad = ShareError::Invalid("operation");
    let text = serde_json::to_string(op).map_err(|_| bad.clone())?;
    let signed = Signed {
        sig: B64.encode(keys.sign.sign(text.as_bytes()).to_bytes()),
        op: text,
    };
    let plain = serde_json::to_vec(&signed).map_err(|_| bad.clone())?;
    let recipients = members
        .iter()
        .map(|m| pq::Recipient::from_str(&m.recipient))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| ShareError::Invalid("member key"))?;
    let encryptor =
        age::Encryptor::with_recipients(recipients.iter().map(|r| r as &dyn age::Recipient))
            .map_err(|_| ShareError::Invalid("member list"))?;
    let mut out = vec![];
    let mut writer = encryptor.wrap_output(&mut out).map_err(|_| bad.clone())?;
    io::Write::write_all(&mut writer, &plain)
        .and_then(|()| writer.finish().map(|_| ()))
        .map_err(|_| bad)?;
    Ok(out)
}

/// Opens an operation of `circle` and verifies who wrote it. `verifier_of` returns the key to check a claimed
/// author against, or `None` for a stranger. Its second argument is what the operation carries, or `None` when a newer
/// app wrote it.
///
/// # Errors
///
/// [`ShareError::Newer`] when a member's newer app wrote it; [`ShareError::Refused`] for anything else: not sealed to
/// us, unknown author, bad signature, other circle.
pub fn open(
    keys: &DeviceKeys,
    sealed: &[u8],
    circle: CircleId,
    verifier_of: impl Fn(DeviceId, Option<&Body>) -> Option<String>,
) -> Result<Op, ShareError> {
    let refused = ShareError::Refused;
    let decryptor = age::Decryptor::new(sealed).map_err(|_| refused.clone())?;
    let reader = decryptor
        .decrypt(std::iter::once(&keys.open as &dyn age::Identity))
        .map_err(|_| refused.clone())?;
    let mut plain = vec![];
    io::Read::read_to_end(&mut io::Read::take(reader, MAX_PLAIN), &mut plain)
        .map_err(|_| refused.clone())?;
    let signed: Signed = serde_json::from_slice(&plain).map_err(|_| refused.clone())?;
    let head: Preamble = serde_json::from_str(&signed.op).map_err(|_| refused.clone())?;
    let op: Option<Op> = if head.version > PROTOCOL {
        None
    } else {
        Some(serde_json::from_str(&signed.op).map_err(|_| refused.clone())?)
    };
    let verifier = verifier_of(head.author, op.as_ref().map(|o| &o.body))
        .and_then(|v| B64.decode(v).ok())
        .and_then(|b| <[u8; 32]>::try_from(b).ok())
        .and_then(|b| VerifyingKey::from_bytes(&b).ok())
        .ok_or_else(|| refused.clone())?;
    let signature = B64
        .decode(signed.sig)
        .ok()
        .and_then(|b| Signature::from_slice(&b).ok())
        .ok_or_else(|| refused.clone())?;
    verifier
        .verify_strict(signed.op.as_bytes(), &signature)
        .map_err(|_| refused.clone())?;
    if head.circle != circle {
        return Err(refused);
    }
    // Only now: a stranger must not be able to stop a phone by claiming a newer version.
    op.ok_or(ShareError::Newer)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{Invite, JoinRequest, verification_code};

    fn member(keys: &DeviceKeys) -> Member {
        Member {
            device: DeviceId::new(),
            principal: PrincipalId::new(),
            person: PersonId::new(),
            name: "x".to_owned(),
            recipient: keys.recipient(),
            verifier: keys.verifier(),
            admin: false,
        }
    }

    #[test]
    fn a_member_reads_and_verifies_and_everyone_else_is_refused() {
        let (a, b, stranger) = (
            DeviceKeys::generate().unwrap(),
            DeviceKeys::generate().unwrap(),
            DeviceKeys::generate().unwrap(),
        );
        let members = [member(&a), member(&b)];
        let op = Op {
            version: PROTOCOL,
            id: Uuid::now_v7(),
            circle: CircleId::new(),
            author: members[0].device,
            body: Body::Roster(Roster {
                version: 2,
                members: members.to_vec(),
            }),
        };
        let sealed = seal(&a, &op, &members).unwrap();
        let by_a = |_: DeviceId, _: Option<&Body>| Some(a.verifier());
        assert_eq!(open(&b, &sealed, op.circle, by_a).unwrap(), op);
        assert_eq!(
            open(&stranger, &sealed, op.circle, by_a),
            Err(ShareError::Refused),
            "not a recipient"
        );
        assert_eq!(
            open(&b, &sealed, op.circle, |_, _| Some(stranger.verifier())),
            Err(ShareError::Refused),
            "signature"
        );
        assert_eq!(
            open(&b, &sealed, op.circle, |_, _| None),
            Err(ShareError::Refused),
            "unknown author"
        );
        assert_eq!(
            open(&b, &sealed, CircleId::new(), by_a),
            Err(ShareError::Refused),
            "other circle"
        );
        let stored = DeviceKeys::from_secret(&b.to_secret()).unwrap();
        assert!(open(&stored, &sealed, op.circle, by_a).is_ok());

        let newer = Op {
            version: PROTOCOL + 1,
            ..op.clone()
        };
        let sealed = seal(&a, &newer, &members).unwrap();
        assert_eq!(open(&b, &sealed, op.circle, by_a), Err(ShareError::Newer));
        assert_eq!(
            open(&b, &sealed, op.circle, |_, _| Some(stranger.verifier())),
            Err(ShareError::Refused),
            "a newer version must be signed too"
        );
    }

    #[test]
    fn invite_and_join_request_detect_tampering() {
        let invite = Invite {
            relay: "https://casa.example".to_owned(),
            circle: CircleId::new(),
            relay_secret: "r".to_owned(),
            pairing_secret: "p".to_owned(),
            admin: "a".to_owned(),
        };
        let pasted = format!("Entra nella famiglia:\n{}\nciao", invite.encode());
        assert_eq!(Invite::decode(&pasted).unwrap(), invite);
        assert!(Invite::decode("regia1.!!").is_err());

        let request = JoinRequest::new(
            "p",
            DeviceId::new(),
            PrincipalId::new(),
            "recipient".to_owned(),
            "verifier".to_owned(),
        );
        assert!(request.authentic("p"));
        assert!(!request.authentic("guess"));
        let mut swapped = request.clone();
        swapped.recipient = "other".to_owned();
        assert!(!swapped.authentic("p"));
        assert_ne!(
            verification_code(&swapped.recipient, &swapped.verifier),
            verification_code(&request.recipient, &request.verifier)
        );
    }
}
