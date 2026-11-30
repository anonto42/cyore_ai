// Cyore's Stage 3 agent: turns plain-English requests into commands with the `intent` model,
// and runs each one only after a safety check and the user's explicit confirmation.
// See agent/README.md and the add-agent design.

pub mod agent;
pub mod builtin;
pub mod embedded;
pub mod memory;
pub mod quoting;
pub mod runner;
pub mod safety;
pub mod shortcuts;
pub mod steps;
pub mod tools;
pub mod windows;
