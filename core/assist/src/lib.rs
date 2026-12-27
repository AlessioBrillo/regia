//! Deterministic assistance for a captured note: `norm-1` normalisation, the `msg-1` reading of when it happens and
//! the due date proposed for a person to confirm; R0 extraction and validation, the measured baseline.
//!
//! Promoted from the AI-01 spike for MVP-1 (roadmap, 2026-12-10) without changing the rules (`r0-rules-1`).
//! Everything here proposes; nothing authorises or executes (README principle 1). No model runtime is chosen
//! (ADR-008/009 stay proposed): R0 is the offline path.

pub mod appointment;
pub mod ask;
pub mod contract;
pub mod due;
pub mod habit;
pub mod list;
mod message;
pub mod normalise;
pub mod parts;
pub mod r0;
pub mod sheet;
pub mod validate;

pub use contract::{Dated, Obj, ObjKind, Outcome, Proposal, TaskRequest};
