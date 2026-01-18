//! Core type definitions for Universal Control
//! 
//! Platform-agnostic input event types that can be serialized across the network.

mod types;
mod error;
mod protocol;

pub use types::*;
pub use error::*;
pub use protocol::*;
