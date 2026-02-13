//! Definitions for BlueOS
//!
//! Note: BlueOS currently does not support process management APIs. Standard
//! library process operations are treated as unsupported on this platform.

#![forbid(unsafe_op_in_unsafe_fn)]
#![stable(feature = "raw_ext", since = "1.1.0")]

pub mod fs;
pub(crate) mod raw;
