//! Serialisable entity-scan result for JavaScript consumption.

use serde::{Deserialize, Serialize};

/// A single scanned entity reference, serialised to JavaScript via
/// `serde-wasm-bindgen`.
#[derive(Serialize, Deserialize)]
pub(crate) struct EntityRefJs {
    pub express_id: u32,
    pub entity_type: String,
    pub byte_offset: usize,
    pub byte_length: usize,
}
