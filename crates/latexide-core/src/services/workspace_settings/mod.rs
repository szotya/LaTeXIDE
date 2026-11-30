//! Internal workspace presentation services.
//!
//! WS-06 command state is Rust-only. This does not implement or extend the v1
//! WorkspacePort settings DTOs, Session authentication, or command dispatch.
pub mod command_registry;
pub mod workspace_observation;
