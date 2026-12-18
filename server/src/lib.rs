//! TrainLookUp server: collects Trafikverket data for Nk/Nr and serves a risk assessment API.
pub mod api;
pub mod assess;
pub mod collector;
pub mod config;
pub mod db;
pub mod prediction;
pub mod state;
pub mod timeutil;

/// Nyköping C (announced signature is "Nkc"; "Nk" exists as a station but has no announcements)
pub const NK: &str = "Nkc";
/// Norrköping C
pub const NR: &str = "Nr";
