# CRY-01 results — reduced run for MVP-3 (2026-12-14)

Owner decision of 2026-12-14 ([roadmap](../../roadmap.md)). This run tests **alternative B only**: per-recipient
sealing with maintained libraries. It does not compare it with MLS (A) or server-managed keys (C), so it can support a
bounded trial, not an adoption.

## Setup

- Code: [`spikes/cry01`](../../../spikes/cry01/src/lib.rs); cases: `spikes/cry01/tests/cases.rs`.
- `age` 0.13.0 with `age::pq` recipients (hybrid ML-KEM/X25519; the classic X25519 ones are deprecated by the
  library), `ed25519-dalek` 3.0.0, `hmac` 0.13, `sha2` 0.11, Rust 1.98.1.
- Linux container on the Windows 11 desktop, release build. **No phone was measured.**
- Command: `cargo test --release -p regia-spike-cry01 -- --nocapture`, three runs, ten repetitions per case.

## Cases

All run cases passed in every repetition. "Copies" are data already downloaded by the device that loses access.

| Case | Future access | Historical data | Copies already downloaded | Residual metadata |
|---|---|---|---|---|
| K-01 create | Members only | None exists | n/a | Circle id, device ids |
| K-02 invite/accept | After the admin adds the device | Only through a snapshot | n/a | Join request: device id, public keys, time |
| K-03 new device | Yes, once added | Not readable; snapshot needed | n/a | One more recipient in later sizes |
| K-04 remove (online) | None: not a recipient, relay refuses | Ciphertext it holds stays readable | Kept | Removal time |
| K-07 data before/after | New member: after only; removed: before only | As above | Kept | Sizes, times |
| K-08 offline revocation | None; its queued operation is refused | As K-04 | Kept | None new |
| K-10 total loss | New join, new keys | From the admin's snapshot, not from a key | Lost with the device | Old device id until removed |
| K-11 leave vs removal | Identical operation | Identical | Kept | Identical |

K-09 was run as a check, not claimed as done: a backup of a removed device's key opens the old ciphertext it could
already read, and nothing sealed after the removal. **K-05 (rotation), K-06 (in flight) and K-12 (racing changes)
were not run.** There is no group key to rotate; a single admin writes the membership, and a lower membership version
is to be refused by the client (tested with the implementation, not here).

K-02 also checks that a join request without the pairing secret, or with swapped keys, is refused, and that someone
who holds the invite gets a different verification code from the person it was meant for.

## Metrics

Body of 600 bytes (about one task envelope). Ranges over the three runs.

| Members | Bytes per operation | Seal | Open |
|---|---|---|---|
| 2 | 4.1–4.2 kB | 0.5–0.9 ms | 4–6 ms |
| 5 | 8.8–8.9 kB | 1.2–1.6 ms | 18–22 ms |
| 50 | about 79 kB | about 4 ms | 1.9 s |

About 1.6 kB per extra recipient. At five members, 100 operations a day is under 1 MB and 2 s of decryption; fifty
members is not usable, which bounds the trial. A membership change is one operation plus one snapshot of the same
shape. Time to take effect on an offline device is "at its next sync" and was not measured.

## Library facts

`age` 0.13.0: MIT/Apache-2.0; its post-quantum recipients rest on `ml-kem`, `x-wing` and `hpke` crates that have no
public audit this repository relies on. `ed25519-dalek` 3.0.0: BSD-3-Clause. `cargo deny` reports no vulnerability;
one unmaintained, compile-time-only crate is ignored with its reason in `deny.toml`. Integration effort and failure
diagnosis were not scored, so no weighted score is given.

## Gate

Passed for the run cases: no access to data created after a removal; residual access is the declared one; recovery
needs no escrow (new join plus snapshot); no primitive written here.

## Effect

[ADR-004](../../adr/004-key-lifecycle-e2ee-mls.md) `accepted (trial, MVP-3)`.
