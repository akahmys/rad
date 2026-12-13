//! `rad`, a coding agent that leaves the decisions to the model: the library the binary runs.
//!
//! The code is being rewritten from nothing (ADR-0011). A transcript is a list of items in
//! the format of the provider's API, as Freehand keeps it (ADR-0013); `responses` is the
//! first such format, `provider` what a service is asked, `turn` the loop, and
//! `transcript`, `journal` and `trace` the history's layers, and `meter` its
//! tokens and cost.

pub mod bash;
pub mod journal;
pub mod meter;
pub mod provider;
pub mod responses;
pub mod trace;
pub mod transcript;
pub mod turn;

#[cfg(test)]
mod tests;
