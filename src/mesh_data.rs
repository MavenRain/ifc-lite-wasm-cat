//! JavaScript-visible mesh data structures.
//!
//! [`MeshDataJs`] wraps a parsed mesh with its IFC entity id and type
//! name, exposing typed-array getters to JavaScript.  Coordinate
//! conversion (IFC Z-up to WebGL Y-up) is performed in Rust to avoid
//! expensive per-vertex iteration on the JS side.

use ifc_lite_geometry_cat::Mesh;
use wasm_bindgen::prelude::*;

/// A single parsed mesh with its IFC metadata, exposed to JavaScript.
///
/// Positions and normals are converted from IFC Z-up to WebGL Y-up
/// at construction time.  Triangle winding order is reversed to
/// compensate for the handedness flip.
#[wasm_bindgen]
pub struct MeshDataJs {
    express_id: u32,
    ifc_type: String,
    positions: Vec<f32>,
    normals: Vec<f32>,
    indices: Vec<u32>,
}

#[wasm_bindgen]
impl MeshDataJs {
    /// IFC Express ID of the source entity.
    #[wasm_bindgen(getter, js_name = expressId)]
    pub fn express_id(&self) -> u32 {
        self.express_id
    }

    /// IFC type name (e.g. `"IfcWall"`).
    #[wasm_bindgen(getter, js_name = ifcType)]
    pub fn ifc_type(&self) -> String {
        self.ifc_type.clone()
    }

    /// Vertex positions as a `Float32Array`.
    #[wasm_bindgen(getter)]
    pub fn positions(&self) -> js_sys::Float32Array {
        js_sys::Float32Array::from(&self.positions[..])
    }

    /// Vertex normals as a `Float32Array`.
    #[wasm_bindgen(getter)]
    pub fn normals(&self) -> js_sys::Float32Array {
        js_sys::Float32Array::from(&self.normals[..])
    }

    /// Triangle indices as a `Uint32Array`.
    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> js_sys::Uint32Array {
        js_sys::Uint32Array::from(&self.indices[..])
    }

    /// Number of vertices.
    #[wasm_bindgen(getter, js_name = vertexCount)]
    pub fn vertex_count(&self) -> usize {
        self.positions.len() / 3
    }

    /// Number of triangles.
    #[wasm_bindgen(getter, js_name = triangleCount)]
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

impl MeshDataJs {
    /// Construct from an IFC mesh, converting Z-up to Y-up and
    /// reversing triangle winding order.
    pub(crate) fn from_mesh(express_id: u32, ifc_type: String, mesh: &Mesh) -> Self {
        // IFC Z-up to WebGL Y-up: (x, y, z) -> (x, z, -y)
        let positions: Vec<f32> = mesh
            .positions()
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[2], -c[1]])
            .collect();

        let normals: Vec<f32> = mesh
            .normals()
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[2], -c[1]])
            .collect();

        // Reverse winding order to compensate for handedness flip.
        let indices: Vec<u32> = mesh
            .indices()
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[2], c[1]])
            .collect();

        Self {
            express_id,
            ifc_type,
            positions,
            normals,
            indices,
        }
    }
}
