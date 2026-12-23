# Shared terrain surfaces

Powered by Poly Haven. Five scanned surfaces from [Poly Haven](https://polyhaven.com/license)
and one procedural material from [ambientCG](https://docs.ambientcg.com/license/) are
distributed under CC0, separately from private installed-game extractions:

| Surface | Source | Physical tile width | TCE use |
|---|---|---|---|
| Grass | [Grass Ground](https://polyhaven.com/a/grass_ground) | 2.51 m | Open ground detail |
| FreshGrass | [Grass004](https://ambientcg.com/view?id=Grass004) | 1.4 m | Warm, moist, non-dormant open-ground blend; procedural source, not a scan |
| Forest | [Forest Ground 04](https://polyhaven.com/a/forest_ground_04) | 3.2 m | Woody-habitat ground litter |
| Rock | [Rock 01](https://polyhaven.com/a/rock_01) | 1.5 m | Steep terrain detail |
| FieldSoil | [Dry Mud Field 001](https://polyhaven.com/a/dry_mud_field_001) | 3 m | Cleared fields, surveyed walking trails and the grain of worked earth |
| Riverbed | [River Small Rocks](https://polyhaven.com/a/river_small_rocks) | 2.9 m | Kernel river-cell bed and bank detail |

`manifest.json` records each original download URL, SHA256, byte count, map role and scale.
`tools/stage-cc0-terrain.py` obtains only 2K color, OpenGL normal and roughness maps,
verifies Poly Haven's upstream checksums, and caches original PNGs and API metadata under ignored
`dist/terrain-source`. Original scans include both 8- and 16-bit channels. The shared PNGs
are normalized to 8-bit RGB/roughness for real-time import; the manifest preserves both
source and prepared hashes. Sixteen-bit grayscale is divided by 257 before quantization.
The initially tried Leafy Grass scan was too pale and leaf-heavy for open ground and is
excluded from the shared kit. Original downloads and diagnostic imports remain in the
ignored staging area; no installed-game assets enter this pipeline.

Grass004 uses the reviewed `Grass004_2K-PNG.zip`, pinned locally to SHA256
`08dc98c95a936794b01b4c406bac578137688e603c678f98bb0512bf1222b274`.
This is a locally recorded digest, not a checksum supplied by ambientCG. Only three
explicit PNG members are read; the archive's other files are neither extracted nor run.
The manifest records archive, original member and prepared hashes. Restaging reproduces
the same manifest and prepared maps.

`unreal/Tools/import_terrain.py` verifies sources and imports reusable textures into
`/Game/Terrain`. Color is sRGB; roughness is linear; normals use BC5 with the OpenGL green
channel flipped. Shader code and manifest hashes control material rebuilding. The regular
Unreal build script imports and cooks the assets; no network or Python runs in the game.

`DaubMaterial` shares those three FieldSoil textures. It takes finer detail
from the scan at a 96 cm repeat and divides out the mean colour before
applying a clay tint. The scan is a visual approximation of worked earth.
It conveys neither local soil composition nor a new material in stores.
The importer fingerprints the Python source as well as shader inputs, so
changing the builder can regenerate Ground and FieldSoil alongside DaubMaterial.

The terrain mesh supplies saved baseline woodland coverage as a vertex weight. It is not
live tree biomass or soil composition. Fields retain their separate progressively cleared
surfaces. The kernel heightfield's slope blends toward rock between approximately 32 and
57 degrees; this is a presentation prior, not a geology/resource inference. Rock uses three
world projections to avoid stretching on steep faces. Grass/litter use horizontal mapping
at their physical scale; all surfaces have detailed normals and roughness. At distance,
detail blends toward measured linear-color averages with broad surface variation to limit
tiling and normal shimmer. Calendar dormancy
and the reported snow line retain their existing kernel connection.

Grass and forest detail now share a world-anchored triangular patch sampler. Three
translated copies of each scan blend with the same weights across color, roughness and
normal maps. The triangles are 1.5 physical scan widths across; the scans themselves
retain their original scale and orientation. This breaks long repeated rows without
introducing resources, habitats or new source images. Rock, riverbed and worked/field
soil retain their existing projections. `-RegularGroundTiling` in `test-unreal.ps1`
selects the original one-sample layout for comparison; it does not change terrain data.

The shader passes the unshifted UV derivatives to
[HLSL SampleGrad](https://learn.microsoft.com/en-us/windows/win32/direct3dhlsl/dx-graphics-hlsl-to-samplegrad)
so changes of patch identifier do not select falsely coarse mip levels. It uses the
existing [Unreal custom material expression](https://dev.epicgames.com/documentation/unreal-engine/custom-material-expressions-in-unreal-engine)
and shared wrapping sampler. The enabled path adds twelve texture reads per ground
pixel; no runtime textures, mesh updates or actors are added. Native evidence and
acceptance status belong to `demos/m3/README.md`.

FreshGrass blends into the dry grass surface with calendar dormancy, regional soil-water
share (0.1–0.45 ramp) and mean temperature (3–12°C ramp). The same cosmetic 7 m/23 m
patch field as ground-cover placement varies its share from 35% to 85% at full vigor.
Color, roughness, normal and distant average use identical weights, retaining the source's
1.4 m scale. It adds nine texture reads on the active three-patch path; branches skip
fresh-map reads when vigor is zero. `-DryGroundOnly` selects the prior surface for comparison.
This is presentation, not plant biomass, species, growth or resources. Daily weather can
change it immediately; it does not model biological response lag. Woodland litter,
mineral selection, worked soils, geometry and collision retain their existing rules.

Three shared material parameters now carry the kernel's regional wild-cover soil-water
share, daily precipitation (mm) and mean temperature (°C). Saturation between 0.25 and 0.9
darkens porous ground gradually, by up to 24% for grass soil and 38% for forest litter.
Daily precipitation reaches its visual maximum at 10 mm, with a 0–5°C warm-weather ramp;
mineral ground responds to that term rather than root-zone storage. Roughness approaches
0.7/0.6/0.45 for grass/litter/mineral surfaces without increasing an already smoother scan.
These are restrained presentation curves, not calibrated surface-water physics. The
reported snow line overrides the wet shading. No new textures, actors or mesh rebuilds
are needed when weather changes.

In the close view, worked soil and cut sward use the same
world-space clod pattern to modulate light, colour and roughness.
Warm, damp days darken and smooth the low spots. The effect fades
as the pattern becomes smaller than a pixel or the camera recedes.
Trail centres, river cells and banks retain their separate shading.
The existing snow layer goes on last. This is an optical estimate
and changes neither the elevation nor the amount of water in a cell.

The input is regional weather at the kernel's reference elevation, not a per-cell soil map,
instantaneous rainfall, local freezing, or the water content of an individual farm. Fields
keep their separate material. Puddles, infiltration, local moisture gradients and rain
particles are not supplied by this change; rock beside water does not become wet merely
because a cosmetic distance test says so.

River cells select the riverbed surface through a transient single-channel data texture.
Its texel centres match the kernel raster, independent of terrain mesh LOD; clamped bilinear
sampling blends across one cell. Only class 1 (river) receives this material, including beds
of temporarily dry reaches. Lakes/ocean are not automatically classified as gravel. The
texture has one mip and costs one byte per displayed raster cell (1 MiB at 1024²). It is
rebuilt when the water raster arrives and disabled when changing/loading worlds. Gravel is
a documented presentation prior, not a claim that the kernel simulates sediment composition.
Color, normal and roughness maps share the source's 2.9 m scale; dormancy does not recolor
river stones. Water shading supplies underwater optics separately.

No displacement changes the heightfield, collision, walking or saves. Surface weights are
rebuilt when a world's habitat raster arrives; no per-frame terrain mesh updates were added.
This does not fix generator valley creases, add plant ecology, simulate surface water, or replace
the need for grass/understory geometry. See `demos/m3/README.md` for runtime validation.

Reproduction from `C:/TCE`:

```powershell
dist/asset-tools/Scripts/python.exe tools/stage-cc0-terrain.py # requires Pillow
tools/build-unreal.ps1 -Package
tools/test-unreal.ps1 -Scenario Woodland
tools/test-unreal.ps1 -Scenario Spike
```

The field material uses the physical dimensions, colour, normal and roughness maps of
Dry Mud Field 001 by Rob Tuytel and Rico Cilliers. World-space coordinates keep neighbouring
pieces continuous at the source's 3 m scale. One clipped mesh follows the terrain faces inside the cleared rectangles. Each polygon
supplies its own field's kernel root-zone water share through UV0.x. The material darkens moderately and lowers roughness as that share rises,
then applies the observer's existing snow line. This is a shading response to soil storage;
the kernel's rainfall and crop yields continue to follow their existing rules.

The walking-trail layer reuses Dry Mud Field 001's three maps and physical scale.
A runtime half-metre coverage texture blends the kernel's surveyed polylines into
Ground, with the existing regional wetness and snow response. It adds no source
asset or license. Scanned surfaces share one wrapping sampler and the two data
masks share a clamped sampler, leaving room for SM5 lighting permutations. Texture
color spaces and BC5 normal reconstruction remain per texture.

Worked platforms, pits and spoil heaps also use Dry Mud Field 001, from the existing
CC0 delivery. `ObserverEarthworks.cpp` consumes `GetEarthworks`; only positive work
and moved volume expose ground. Linear banks/ditches are not treated as rectangles.
The half-metre, 1024² RG8 cache covers 512 m around the camera, shifts on 64 m world
increments and fades over its outer 16 m. It costs 2 MiB each on CPU and GPU. Red
records area coverage. Green weights coverage by the amount dug per square metre.
A change in the quantized weight refreshes the surface independently of vegetation.
Dry Mud Field 001 uses the same world-space patch coordinates for colour, normal
and roughness. Surveyed foot traffic smooths the clods even on worked plots.
Both surfaces respond to wetness and snow.
It adds no geometry, collision, resources or extraction permissions. Terrain remains
the kernel's heightfield; individual pit faces and spoil morphology are not supplied
by this surface mask. Vegetation exclusion uses the full worked footprints beyond
the material-cache radius. Native validation checks source counts, retained plants,
interior/background texels, material bindings and overlapping camera windows.
