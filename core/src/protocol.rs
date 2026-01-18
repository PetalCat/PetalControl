use serde::{Deserialize, Serialize};
use crate::InputEvent;
use crate::Result;
use std::io;

/// Network packet structure
/// Simple framing: We send newline-delimited JSON for MVP (simplest to debug)
/// Or length-prefixed. Let's go with length-prefixed for robustness.
/// 
/// Wire format:
/// [4 bytes length (u32 little endian)][JSON payload]

#[derive(Debug, Serialize, Deserialize)]
pub struct Packet {
    pub event: InputEvent,
}

impl Packet {
    pub fn new(event: InputEvent) -> Self {
        Self { event }
    }
}
