//! # IFC-Lite WASM Bindings
//!
//! WebAssembly bindings for the IFC-Lite parsing and geometry
//! pipeline, built on [`comp_cat_rs`].
//!
//! ## JavaScript Usage
//!
//! ```javascript
//! import init, { IfcAPI, version } from 'ifc-lite-wasm-cat';
//!
//! await init();
//! const api = new IfcAPI();
//!
//! // Parse an IFC file
//! const result = api.parse(ifcText);
//! console.log(`Entities: ${result.entityCount}`);
//!
//! // Scan entities
//! const entities = api.scanEntitiesFast(ifcText);
//!
//! // Extrude a rectangle and get GPU-ready mesh
//! const mesh = api.extrudeRectangle(2.0, 1.0, 3.0, 1);
//! console.log(`Triangles: ${mesh.triangleCount}`);
//!
//! console.log(`Version: ${version()}`);
//! ```

use wasm_bindgen::prelude::*;

mod api;
mod mesh_data;
mod scan_result;

pub use api::IfcAPI;
pub use mesh_data::MeshDataJs;

/// Initialise the WASM module (sets up panic hooks).
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Return the crate version string.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
