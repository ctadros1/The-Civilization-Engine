# Local asset pipeline

Personal game inventories, installation paths and extraction handoffs stay local.
Keep incoming files under ignored `dist/local-assets/incoming/` and private Unreal
imports under `unreal/Content/LocalAssets/`. See the [Unreal guide](../../unreal/README.md)
for build options. Only use assets whose terms permit the intended use.

## Shared vegetation alternative — 2026-11-04

The November 5 continuation also integrates Poly Haven's CC0 Tree Small 02 as a
69,308-triangle Nanite tree with ten 1K maps, source/prepared hashes and reproducible
preparation in [the vegetation guide](../vegetation/README.md). Kernel habitat selects
existing candidates; calendar dormancy removes leaves in winter. This adds visual
variety without importing another proprietary game asset or adding resource stocks.

The shared build now uses two [CC0 Poly Haven fir variants](../vegetation/README.md),
with source hashes, import instructions and known limits. Installed-game extraction
reports establish technical readiness, not permission to reuse the assets. No game-derived
vegetation was added to the shared kit in this continuation; incoming files remain isolated.

The shared [CC0 terrain surfaces](../terrain/README.md) add scanned grass/soil, forest litter
and rock with color, normals and roughness. Their importer verifies source/prepared hashes;
the renderer selects appearances from saved habitat and terrain slope. No additional
game-derived assets were required for this surface-material continuation.

The November 5 fresh/dry terrain blend adds CC0 ambientCG Grass004 through that shared
pipeline: three 2K maps from a pinned archive, with imported color-space/normal settings
verified in Unreal. This procedural material is not a scan or game extraction. Existing
incoming game resources remain isolated; no additional game reuse permission is inferred.

CC0 Grass Medium 01 now supplies shared ground-cover geometry and five maps, including
dry color and wind vertex weights. Provenance, preparation and limits are in the shared
vegetation guide above. Incoming game vegetation remains staged and was not required.

On November 5, [Poly Haven Fern 02](https://polyhaven.com/a/fern_02) was prepared and
integrated as shared CC0 understory. Seven cached source files, including lossless
normal/roughness PNG alternatives, have verified upstream MD5s and recorded URLs,
SHA256s and sizes. Four UV-mapped static variants (784–2,384 triangles, 0.21–0.43 m
tall) now have ground pivots, rooted wind weights and one shared Unreal material.
The prepared geometry and four 1K maps are tracked in
`art/vegetation/understory-manifest.json`; original Blender/EXR files remain under
ignored `dist/vegetation-source/fern_02`. Placement uses saved woodland habitat,
existing ground-cover budgets and land-use exclusions. Calendar, snow, wind and
soil state drive presentation; individual fern ecology is not simulated.
See the [pipeline](../vegetation/README.md#woodland-understory--november-5) and
[native validation](../../demos/m3/README.md#woodland-understory).
No installed-game files were extracted or modified for this addition.
