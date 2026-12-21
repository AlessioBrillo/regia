//! Deterministic assistance for a captured note: `norm-1` normalisation, R0 rule-based extraction, validation of
//! every proposal against the input, and the due date proposed for a person to confirm.
//!
//! Promoted from the AI-01 spike for MVP-1 (roadmap, 2026-12-10) without changing the rules (`r0-rules-1`).
//! Everything here proposes; nothing authorises or executes (README principle 1). No model runtime is chosen
//! (ADR-008/009 stay proposed): R0 is the offline path.

pub mod contract;
pub mod due;
pub mod habit;
pub mod list;
pub mod normalise;
pub mod parts;
pub mod r0;
pub mod validate;

pub use contract::{Dated, Obj, ObjKind, Outcome, Proposal, TaskRequest};
