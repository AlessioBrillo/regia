# ADR-004 — Key lifecycle, E2EE and MLS

- Status: accepted (trial, MVP-3, 2026-12-14; amended 2026-12-27)
- Date: 2026-11-07
- Owner: Principal Engineer (area owners per [GOVERNANCE](../../GOVERNANCE.md))
- Requirements: AR-05, R-02, R-09

## Context

Group key agreement for circles, member add/remove, device add, rotation, offline-at-revocation, backup and recovery. MLS (RFC 9420) is a candidate; it does not solve identity, recovery, application authorization or persisted-object encryption (report §4.5).

## Alternatives considered

A. MLS via a maintained, verified implementation.
B. Per-circle symmetric keys with an audited key-wrapping scheme.
C. Server-managed encryption for some labels only.

## Evaluation method

Spike CRY-01: create circle, invite, accept, add device, remove member, rotate, in-flight messages, persisted data, offline at revocation, backup, restore. Distinguish future access, historical data, previously downloaded copies and residual metadata.

## Decision

**Trial, for one family circle of at most five devices** (owner decision 2026-12-14): alternative B without a group
key. Each operation is signed with the author's Ed25519 device key and sealed with `age` post-quantum recipients to
the devices that are members at that moment. The admin alone signs the membership. Joining needs the pairing secret
from the invite code and a verification code the admin compares. No proprietary cryptography. MLS (A) is neither
rejected nor evaluated; identity by passkey (owner answer 2) is deferred.

### Amendment, 2026-12-27: a second manager, and deletion that deletes

Written before the code (owner decisions of the same day, [#145](https://github.com/AlessioBrillo/regia/issues/145)). One
manager was a single point of failure: with that phone lost, nobody could invite or remove any more.

- **At most two managers.** A manager can make another member one, or take it back; each can remove the other's phone, so
  that a lost one can be replaced. Nobody can remove themselves from the role: the family always has a manager.
- **Who is believed.** A member list or a snapshot is accepted only if signed by a device that the last accepted list
  calls a manager. A phone that joins believes the key in its invite until the first list arrives. No new cryptography.
- **Two changes at once.** Every change of membership names the epoch it was decided on and the relay refuses it when that
  has moved: the second manager reads the first one's list and tries again. The relay says which device made the last
  change. Only that phone repairs a change whose answer was lost; the other steps in after an hour, because its owner may
  have lost the phone in between.
- **Deleted means deleted.** A note in the bin for 30 days loses its text, its source and its words in the index, on
  every phone that has it. What stays is the audit, without content, and for a shared one its id, so that a phone that
  was away does not bring it back.
- **The relay forgets too.** A manager's phone publishes the whole state at least every 30 days. Older operations are
  deleted once every active device has read past it, or after 60 days. The snapshot is therefore applied to known
  objects too, when it is newer than what the phone has seen.

Accepted: a removed manager who colludes with the relay can deceive a phone that has not yet received the removal. A phone
away for more than 60 days, in a family that changed both managers meanwhile, has to join again.

## Evidence

[CRY-01 reduced run](../experiments/cry-01/results-mvp3.md): cases K-01..K-04, K-07, K-08, K-10, K-11.

## Consequences

A new device cannot read earlier operations: the admin publishes a snapshot when the membership changes. About
1.6 kB per recipient per operation. Device keys are files in app-private storage.

## Migration / rollback

The sealed format carries a version. Leaving the trial means a new circle and a snapshot; device data is untouched.

## Residual risks

Removed members keep what they received (R-25); key extraction from a phone (R-24); relay sees metadata and can delay
or drop (R-23); `age` post-quantum dependencies are not audited as far as this repository knows.

## Conditions to reopen

More than five devices, organisations (G4), a third manager, iOS, a library advisory, or a case outside the run that
shows access after removal.
