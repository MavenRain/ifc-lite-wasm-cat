//! Main `IfcAPI` exposed to JavaScript via `wasm_bindgen`.
//!
//! Provides entity scanning, parsing, and profile extrusion backed by
//! `comp-cat-rs` effects.

use wasm_bindgen::prelude::*;

use ifc_lite_core_cat::scan::{build_entity_index, scan_next};
use ifc_lite_core_cat::parse_entity;
use ifc_lite_geometry_cat::{extrude_profile, Profile2D};

use crate::mesh_data::MeshDataJs;
use crate::scan_result::EntityRefJs;

// ═══════════════════════════════════════════════════════════════════
// Helpers
// ═══════════════════════════════════════════════════════════════════

/// Safely set a property on a JS object.
#[inline]
fn set_prop(obj: &JsValue, key: &str, value: &JsValue) -> bool {
    js_sys::Reflect::set(obj, &JsValue::from_str(key), value).unwrap_or(false)
}

// ═══════════════════════════════════════════════════════════════════
// IfcAPI
// ═══════════════════════════════════════════════════════════════════

/// Main IFC-Lite API for JavaScript.
///
/// ```javascript
/// import init, { IfcAPI, version } from 'ifc-lite-wasm-cat';
///
/// await init();
/// const api = new IfcAPI();
/// const result = api.parse(ifcData);
/// console.log(`Entities: ${result.entityCount}`);
/// ```
#[wasm_bindgen]
pub struct IfcAPI {
    #[allow(dead_code)]
    ready: bool,
}

#[wasm_bindgen]
impl IfcAPI {
    /// Create and initialise the API.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        #[cfg(feature = "console_error_panic_hook")]
        console_error_panic_hook::set_once();
        Self { ready: true }
    }

    /// `true` once the WASM module is ready.
    #[wasm_bindgen(getter, js_name = isReady)]
    pub fn is_ready(&self) -> bool {
        self.ready
    }

    /// Crate version string.
    #[wasm_bindgen(getter)]
    pub fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    // ── Parsing ─────────────────────────────────────────────────────

    /// Parse an IFC string and return an object with `entityCount` and
    /// `entityTypes`.
    #[wasm_bindgen]
    pub fn parse(&self, content: &str) -> JsValue {
        let bytes = content.as_bytes();
        let counts = std::iter::successors(
            scan_next(bytes, 0),
            #[allow(clippy::needless_borrows_for_generic_args)]
            |&(ref _e, pos)| scan_next(bytes, pos),
        )
        .fold(
            std::collections::HashMap::<String, usize>::new(),
            |mut acc, (entity, _)| {
                *acc.entry(entity.type_name().to_string()).or_insert(0) += 1;
                acc
            },
        );

        let total: usize = counts.values().sum();

        let result = js_sys::Object::new();
        #[allow(clippy::cast_precision_loss)]
        set_prop(&result, "entityCount", &JsValue::from_f64(total as f64));

        let types_obj = js_sys::Object::new();
        counts.iter().for_each(|(name, count)| {
            #[allow(clippy::cast_precision_loss)]
            set_prop(
                &types_obj,
                name,
                &JsValue::from_f64(*count as f64),
            );
        });
        set_prop(&result, "entityTypes", &types_obj.into());

        result.into()
    }

    // ── Scanning ────────────────────────────────────────────────────

    /// Fast SIMD-accelerated entity scan.
    ///
    /// Returns a JavaScript array of
    /// `{ expressId, entityType, byteOffset, byteLength }` objects.
    #[wasm_bindgen(js_name = scanEntitiesFast)]
    pub fn scan_entities_fast(&self, content: &str) -> JsValue {
        let bytes = content.as_bytes();
        let refs: Vec<EntityRefJs> = std::iter::successors(
            scan_next(bytes, 0),
            #[allow(clippy::needless_borrows_for_generic_args)]
            |&(ref _e, pos)| scan_next(bytes, pos),
        )
        .map(|(entity, _)| EntityRefJs {
            express_id: entity.id().value(),
            entity_type: entity.type_name().to_string(),
            byte_offset: entity.start(),
            byte_length: entity.end() - entity.start(),
        })
        .collect();

        serde_wasm_bindgen::to_value(&refs).unwrap_or_else(|_| js_sys::Array::new().into())
    }

    // ── Decode single entity ────────────────────────────────────────

    /// Decode one entity by its line text and return a JS object
    /// with `id`, `type`, and `attributes`.
    #[wasm_bindgen(js_name = decodeEntity)]
    pub fn decode_entity(&self, line: &str) -> JsValue {
        parse_entity(line).map_or_else(
            |_| JsValue::NULL,
            |(id, ifc_type, attrs)| {
                let obj = js_sys::Object::new();
                #[allow(clippy::cast_precision_loss)]
                set_prop(&obj, "id", &JsValue::from_f64(f64::from(id.value())));
                set_prop(&obj, "type", &JsValue::from_str(ifc_type.name()));
                #[allow(clippy::cast_precision_loss)]
                set_prop(
                    &obj,
                    "attributeCount",
                    &JsValue::from_f64(attrs.len() as f64),
                );
                obj.into()
            },
        )
    }

    // ── Geometry ────────────────────────────────────────────────────

    /// Extrude a rectangle profile and return a [`MeshDataJs`].
    ///
    /// This is a convenience method demonstrating how geometry
    /// processing composes with the WASM boundary.  The extrusion
    /// is computed via `comp-cat-rs` `Io` and `run` is called here
    /// at the WASM boundary.
    #[wasm_bindgen(js_name = extrudeRectangle)]
    pub fn extrude_rectangle(
        &self,
        width: f64,
        height: f64,
        depth: f64,
        express_id: u32,
    ) -> Option<MeshDataJs> {
        let profile = Profile2D::rectangle(width, height);
        extrude_profile(&profile, depth, None)
            .run()
            .ok()
            .map(|mesh| MeshDataJs::from_mesh(express_id, "IfcExtrudedAreaSolid".into(), &mesh))
    }

    /// Extrude a circle profile and return a [`MeshDataJs`].
    #[wasm_bindgen(js_name = extrudeCircle)]
    pub fn extrude_circle(
        &self,
        radius: f64,
        depth: f64,
        express_id: u32,
    ) -> Option<MeshDataJs> {
        let profile = Profile2D::circle(radius);
        extrude_profile(&profile, depth, None)
            .run()
            .ok()
            .map(|mesh| MeshDataJs::from_mesh(express_id, "IfcExtrudedAreaSolid".into(), &mesh))
    }

    // ── Index utilities ─────────────────────────────────────────────

    /// Build an entity index and return it as a JS `Map<expressId, {start, end}>`.
    #[wasm_bindgen(js_name = buildEntityIndex)]
    pub fn build_entity_index(&self, content: &str) -> JsValue {
        let index = build_entity_index(content);
        let map = js_sys::Map::new();
        index.iter().for_each(|(id, &(start, end))| {
            let key = JsValue::from_f64(f64::from(id.value()));
            let val = js_sys::Object::new();
            #[allow(clippy::cast_precision_loss)]
            {
                set_prop(&val, "start", &JsValue::from_f64(start as f64));
                set_prop(&val, "end", &JsValue::from_f64(end as f64));
            }
            map.set(&key, &val.into());
        });
        map.into()
    }
}

impl Default for IfcAPI {
    fn default() -> Self {
        Self::new()
    }
}
