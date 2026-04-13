// lib.rs
use uint::construct_uint;
construct_uint! {
    // 256-bit unsigned integer.
    // The inner type is a tuple of 4 64-bit words, which can represent a 256-bit number.
    pub struct U256(4);
}
pub mod sha256;
pub mod types;
pub mod util;
pub mod crypto;