//! The control protocol spoken by Sony Bluetooth headphones over RFCOMM.
//!
//! [`frame`] handles the wire format; [`command`] maps typed requests and events to payloads.

pub mod command;
pub mod frame;

pub use command::*;
pub use frame::{DataType, Frame, FrameDecoder, FrameError};
