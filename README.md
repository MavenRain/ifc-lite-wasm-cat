# ifc-lite-wasm-cat

WebAssembly bindings for IFC-Lite, built on
[comp-cat-rs](https://github.com/MavenRain/comp-cat-rs).

## Overview

This crate exposes the IFC parsing and geometry pipeline to
JavaScript/TypeScript via `wasm-bindgen`.  All `comp-cat-rs` effects
(`Io`, `Stream`) are `run` at the WASM boundary; JavaScript receives
plain objects, typed arrays, and GPU-ready mesh buffers.

## JavaScript Usage

```javascript
import init, { IfcAPI, version } from 'ifc-lite-wasm-cat';

await init();
const api = new IfcAPI();

// Parse an IFC file
const result = api.parse(ifcText);
console.log(`Found ${result.entityCount} entities`);

// Fast entity scan
const entities = api.scanEntitiesFast(ifcText);

// Decode a single entity line
const entity = api.decodeEntity('#1=IFCWALL(...);');

// Extrude a rectangle and get GPU-ready mesh
const mesh = api.extrudeRectangle(2.0, 1.0, 3.0, 1);
const positions = mesh.positions;   // Float32Array
const normals   = mesh.normals;     // Float32Array
const indices   = mesh.indices;     // Uint32Array

// Build entity byte-offset index
const index = api.buildEntityIndex(ifcText);

console.log(`Version: ${version()}`);
```

## API Surface

| Method | Returns | Description |
|--------|---------|-------------|
| `parse(content)` | `{ entityCount, entityTypes }` | Scan and count entities by type |
| `scanEntitiesFast(content)` | `[{ expressId, entityType, byteOffset, byteLength }]` | SIMD-accelerated entity scan |
| `decodeEntity(line)` | `{ id, type, attributeCount }` | Decode a single STEP entity line |
| `extrudeRectangle(w, h, d, id)` | `MeshDataJs` | Extrude a rectangle profile |
| `extrudeCircle(r, d, id)` | `MeshDataJs` | Extrude a circle profile |
| `buildEntityIndex(content)` | `Map<id, { start, end }>` | Build byte-offset index |
| `version` | `string` | Crate version |

## `MeshDataJs`

GPU-ready mesh with IFC Z-up to WebGL Y-up conversion applied at
construction time.

| Property | Type | Description |
|----------|------|-------------|
| `expressId` | `number` | IFC entity id |
| `ifcType` | `string` | Type name |
| `positions` | `Float32Array` | Vertex positions (Y-up) |
| `normals` | `Float32Array` | Vertex normals (Y-up) |
| `indices` | `Uint32Array` | Triangle indices |
| `vertexCount` | `number` | Vertex count |
| `triangleCount` | `number` | Triangle count |

## Build

```bash
# Native (for testing compilation)
cargo build

# WASM
wasm-pack build --target web
```

## License

Licensed under either of

- Apache License, Version 2.0
- MIT license

at your option.
