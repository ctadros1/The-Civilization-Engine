# Shared vegetation kit

## Seasonal broadleaf tree — November 5

[Tree Small 02](https://polyhaven.com/a/tree_small_02) adds one CC0 branching tree form.
`broadleaf-manifest.json` records source URLs, SHA256s, prepared files, dimensions and
material bindings. The 495,533-triangle source LOD1 is reduced to 69,308 triangles,
retaining UVs and three surface slots. Preparation repairs degenerate normals and seats
seven basal-rim vertices below the pivot. The prepared mesh is 2.93 × 4.30 × 4.67 m,
including that buried rim. Interior instances use a scale of 0.8–1.2. Ten 1K maps supply
branch, leaf and trunk color, normals and roughness, plus leaf alpha.

```powershell
python tools/stage-cc0-vegetation.py --asset tree_small_02
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' --background --factory-startup --disable-autoexec --python-exit-code 1 --python C:/TCE/art/vegetation/prepare_broadleaf.py
python tools/prepare-broadleaf-textures.py
tools/build-unreal.ps1 -SkipKernel -Package
tools/test-unreal.ps1 -Scenario Woodland -Zoom 900 -ValidateFoliage -RequireBroadleaf
```

One Nanite instanced pool shares the existing woodland candidate grid and total budget.
`tce.WoodlandBroadleafShare` defaults to 0.45; its probability decreases toward 35% of
that value in dense woody habitat. The observer samples eight directions at
10 and 24 m from each retained root. More open surroundings favor smaller
broadleaf forms and lower the scale of either form by up to 58%. The
variation along the margin uses the same world-space noise as ground cover.
A fully wooded neighborhood retains the interior palette and scale.
Zero restores the preceding fir-only palette at
identical candidate positions. This is visual variety within authoritative habitat,
not species distribution, age, live biomass or additional harvestable resources.
Water, building, cleared-field and worked-earth exclusions remain authoritative.

Connected leaf islands carry a constant vertex value. Calendar dormancy tints then
removes leaves progressively; dormancy one leaves the woody branches exposed. Trunks
and branches retain snow-line shading, while existing bounded wind fixes the root and
fades with distance. No per-tree actor, saved state or kernel change is introduced.
Native summer/winter, ground-contact, camera/terrain restoration and budget checks are
recorded in [the M3 evidence](../../demos/m3/README.md#seasonal-broadleaf-woodland).
This is one small-tree scan; realistic species diversity, succession and individual
felling remain open. The bare winter branch geometry is visibly simplified.

## Woodland understory — November 5

Four [CC0 Fern 02 variants](https://polyhaven.com/a/fern_02) supply low woodland foliage.
`understory-manifest.json` records original URLs/checksums, prepared meshes and maps,
dimensions and material bindings. The source meshes contain 784, 2,384, 2,248 and 816
triangles and stand 0.21–0.43 m tall before instance variation. Display offsets are
removed; UVs are retained, pivots touch the ground and the first 2 cm has zero wind
weight. The importer checks source hashes, UV/color presence, slot count and scale.

```powershell
python tools/stage-cc0-vegetation.py --asset fern_02
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' --background --factory-startup --disable-autoexec --python C:/TCE/art/vegetation/prepare_understory.py
python tools/prepare-understory-textures.py
tools/build-unreal.ps1 -SkipKernel -Package
tools/test-unreal.ps1 -Scenario Woodland -Zoom 1200 -ValidateFoliage -RequireUnderstory
```

Four Nanite instanced pools share one masked, two-sided material and four 1K maps.
They replace a fraction of existing ground-cover candidates within the same radius
and instance cap. Saved woody habitat above 25% permits them; the share rises
smoothly toward `tce.UnderstoryShare` (default 0.55, range 0–1). World-coordinate
hashes choose variants and 0.8–1.3 scale. This represents baseline habitat, not
individual simulated plants, harvestable fern stocks or a new ecology model.

The existing water/slope, building, cleared-field and surveyed-trail exclusions
apply to each variant's rotated bounds, including 12 cm wind clearance. Roots
follow displayed terrain. The kernel calendar, snow line, wind and regional soil
saturation drive appearance. Brown seasonal/drought tint is derived from the fresh
scan; it is an approximation, not a photographed dry state or simulated plant death.
Wind uses fixed roots and squared height weights. Temporal coverage fades between
25 and 65 m from the camera; wind stops at 65 m and instances cull by 70 m.

Native validation results and captures are recorded in [the M3 record](../../demos/m3/README.md).

## Fir source and preparation

Two fir variants from [Poly Haven's Fir Tree 01](https://polyhaven.com/a/fir_tree_01),
released under [CC0](https://polyhaven.com/license). Powered by Poly Haven.
This is permission-cleared shared content, separate from the private game extractions.

`manifest.json` records source URLs, source and prepared SHA256 digests, mesh dimensions,
material slots and triangle counts. `tools/stage-cc0-vegetation.py` caches the original
Blender file and maps under ignored `dist/vegetation-source/`; `prepare.py` exports
the artist's LOD2 variants (70,661 and 54,927 triangles), preserving UVs and material slots.
A small patch of photographed soil is part of each trunk scan. Its open rim was visible
above the terrain at many trees. Preparation now finds the boundary below 40 cm, retains
the inner 18 cm radius, and bends the surrounding scan below the ground. The blend fades
out before 60 cm height. Each boundary vertex must end at least its radial distance plus
1.9 cm below the pivot, enough for a planar 45-degree downslope in any rotation. The
manifest records the boundary measurement. This adds no per-tree runtime work.

The second variant's display offset is removed. Both pivots remain at ground level.
The source's generic corner-vector `UVMap` attribute is explicitly converted to an FBX
UV layer. Exporting the source unchanged loses these coordinates and produces incorrect
texture sampling; the first runtime capture caught this problem.

Reproduction, from the repository root:

```powershell
python tools/stage-cc0-vegetation.py
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' --background --python C:/TCE/art/vegetation/prepare.py
tools/build-unreal.ps1 -Package
tools/test-unreal.ps1 -Scenario Woodland
```

The Unreal importer checks hashes and metre-to-centimetre scale, assigns base color,
roughness and OpenGL normals (green channel flipped), and uses masked two-sided foliage
for needle cards. Nanite uses area preservation. No collision or navigation objects are
created. The bark material approximates the source's blended trunk shader; source wind,
vertex masking and displacement are not reproduced. The initial missing-UV export produced tangent warnings; converting the source attribute
removed those warnings. The corrected packaged capture shows textured needle silhouettes
and shadows, but bright ground/lighting and lack of understory still limit realism.

The needle cards use the source material's 0.8 diffuse value and multiply tint. During
preparation Blender evaluates the artist's position noise and colour ramp at mesh vertices.
The first FBX colour layer stores that scalar in red. Unreal interpolates it across each
card. This samples the pattern once per variant and keeps noise evaluation out of the
runtime shader. A separate 1K linear mask controls transmitted light together with alpha.
The source material applies a factor of two to that mask and 1.1 saturation to its
transmitted colour. Snow covers the diffuse response and suppresses transmission.
The manifest records the mask's source hash and each mesh's baked range.

For generated vegetation meshes, the importer sets both the saved FBX reimport option and
the incoming task to replace vertex colours. It checks the imported mesh description before
blessing the new source digest. This also protects the grass wind weights. In the reimport
regression both fir FBXs contained the tint, yet exports from Unreal had no colour layer.
After correction, FBXs exported back from Unreal contained median red weights of 0.400
and 0.396. See the [packaged comparisons](../../demos/m3/README.md).

Instances illustrate the kernel's saved woody-clearance habitat, with water excluded.
Field preparation and building plots remove instances. They are not individual resource
trees: felling, tree age, species ecology and regrowth remain open. Bounded tree wind
is now implemented as described below.
Snow-line surface shading is now connected as described below.
The initial palette is fir only; it is not a claim that every woodland is a fir ecosystem.
Placement is stable in world coordinates. The resident region defaults to 600 metres around
the ground focus, expanding with zoom up to 1000 m. `tce.WoodlandRadius` sets its minimum
(150–1000 m), and `tce.WoodlandMaxInstances` sets a shared budget (256–16000; default 8000;
zero disables trees). Changes apply on the next foliage refresh. A 10 m candidate grid
bounds traversal; nearest candidates survive a full budget, without changing their transforms.
The two existing Nanite ISM pools receive batched transforms; no per-tree actors were added.
Cull distances include the camera's offset from the ground focus. Camera movement/zoom,
terrain/habitat updates and changed clearing footprints refresh vegetation. Roof work,
component wear and crop changes with identical footprints no longer rebuild it.

Packaged probes verify shared transforms after a 32 m camera shift, habitat/water/clearing
exclusion, roots on terrain, candidate/instance bounds and restored counts. Default, 256-tree
and disabled budgets pass. The 496-person wide village view now holds 2108 trees instead of
104, at 1440p frame mean/p99 5.762/7.675 ms versus 5.608/7.369 ms before. These are short
observations on this GPU, not city-scale acceptance. The forest is visible from above, but
pale distant foliage, regular spacing and abrupt habitat edges remain quality limitations.

No installed-game vegetation has been added to the shared kit. Extraction compatibility
reports alone do not establish permission for reuse under the owner's current requirement.

## Woodland materials and weather — November 4

The original Blender needle shader has Specular IOR Level zero; the import now preserves
that choice. The previous Unreal default introduced reflections absent from the source.
A before/after native comparison shows only a small brightness reduction, not a resolution
of pale canopy lighting. Texture color spaces, roughness and normal connections were
inspected and are correct. Source procedural color variation remains an approximation.
All material versions now follow the importer hash so tree shader edits cannot silently
reuse the old literal version.

Four shared dynamic materials bind the kernel's snow line to all eight slots across the
two tree pools. Altitude and upward-facing geometry select snow color and roughness;
needle cards use both faces and snow suppresses their light transmission. Vertical trunk
faces remain exposed. Evergreen foliage does not use grass dormancy. No displacement,
snow load, accumulation simulation, extra actors or per-tree material instances were added.
The ±25 cm snow-line transition and face-slope blend are presentation choices.

Packaged summer and winter checks confirm every slot matches the kernel value (no-snow
sentinel and 0 m respectively). `tools/test-unreal.ps1 -Scenario Winter -WoodlandView`
focuses existing uncleared woodland after 300 simulated days. Terrain edit/restore and
save/load checks pass. See `demos/m3/README.md` for captures and measured costs.

## Ground cover — November 4

[Grass Medium 01](https://polyhaven.com/a/grass_medium_01), also CC0, replaces the small
cone grass. The patch now combines 39 of the artist's tall, small and tiny LOD2
tufts in an elliptical spiral. It measures 0.890 × 0.795 × 0.326 metres and
uses 5,169 triangles. The large and medium LOD2 sources included crossed
planes that stood out in overhead views. The exporter checks the source
digest, face areas, triangle budget and pivot. Each tuft has a grounded pivot,
real UVs and root-to-tip vertex weights for wind. Five 1K maps retain color, dry color,
alpha, normals and roughness. `grass-manifest.json` records original and prepared hashes,
source object names, dimensions and import slots. No resource stock is created.

```powershell
python tools/stage-cc0-vegetation.py --asset grass_medium_01
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' --background --python C:/TCE/art/vegetation/prepare_grass.py
& 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe' --background --python C:/TCE/art/vegetation/prepare_grass.py -- --thatching
# Requires Pillow; the local asset-tools environment already has it.
dist/asset-tools/Scripts/python.exe tools/prepare-grass-textures.py
tools/build-unreal.ps1 -Package
tools/test-unreal.ps1 -Scenario GroundCover -Zoom 600
```

The second Blender export builds the gatherable tall grass from the same CC0 source.
Three of its tall tufts make a single 447-triangle clump, 0.52 m wide and 1.04 m high.
It shares the ground-cover textures, seasonal material and root-to-tip wind weights.
The M3 observer samples the kernel's combined reeds and tall-grass stock to place it.
Each accepted six-kilogram display sample proposes three to eight instances in a clump.
World-space noise varies height, spread and tint. Every root stays in the sampled stock
patch and the wind-expanded bounds must clear water, cultivated plots, buildings,
earthworks and surveyed trails. The instance count measures rendering cost. Use
kernel kg/ha for biomass.
The manifest lists the three source objects and the digest of the exported FBX.

The shared importer verifies hashes/scale, preserves vertex colors and compiles a masked,
two-sided foliage material with Nanite area preservation. Broad upward shading normals
retain scanned detail; roughness is at least 0.65 and specular 0.2 to limit card glints.
The opacity mask fades detail between 25 and 65 metres from the camera through Unreal's
`DitherTemporalAA` material function, preserving blade silhouettes instead of eroding the
source mask. This uses temporal reconstruction; faint distant stippling remains visible.
Calendar dormancy mixes the source dry map; the kernel snow line supplies snow shading. Kernel wind direction
and speed drive bounded tip displacement, with roots fixed. The oscillation is cosmetic
render time, including while paused; it does not simulate grass mechanics or tree motion.

Stable PCG world cells follow terrain slope, avoid water and cleared fields/building plots,
and thin under baseline woody habitat. Two smooth world-space variation scales (7 and 23 m)
group the decorative tufts into patches, with correlated density and size. Uniform mesh
scale ranges from 0.6375 to 2.99 (roughly 0.21–0.97 m source height before the woodland
height reduction). These are presentation priors, not inferred fertility or growth.
Clearing checks include the rotated mesh bounds and maximum 12 cm wind bend, retaining
at least the previous 1.2 m root margin. Default radius is 80 m, candidate density 0.75/m²,
and candidate/instance budget 20,000. Console variables `tce.GrassRadius`,
`tce.GrassDensity` and `tce.GrassMaxInstances` change these on the next foliage rebuild;
zero budget disables grass. The terrain probe checks shared transforms after a 32 m view
shift, restores the view, and checks roots after terrain edits. Packaged demos also inspect
actual grass bounds against cleared building/field plots and check water, roots and budget.
Within 4.8 m of a worked plot, some PCG roots skipped by the habitat
thinning pass can carry grass. These candidates use the original grass
mesh at full size for the bounds checks. They obey the same 1.2 m root
margin, trail exclusion, wind sweep, ground fit and final taper as the
other tufts. The extra chance falls to zero at 4.8 m and never takes a
fern's place. No second sampling grid or resource stock is involved.
Fine variation over 1.8 m controls both the chance of extra tufts and
how quickly their height recovers away from clearance. The seasonal
grass scan follows the rendered tuft footprints on these margins.
Outside the trail exclusion, nearby wear also reduces the height of
grass and ferns without moving the root. Use `-NoVerge` for a control and
`-RequireVerge` for the full diagnostic, including actual root distances.
Each rebuild first selects plots near the cover circle, expanded by the maximum possible
rotated patch reach. Candidate checks use this conservative subset. Add `-ValidateFoliage`
to `tools/test-unreal.ps1` to compare every eligible candidate with the original full scan;
do not use that diagnostic run to measure rebuild speed.
For trees, each rebuild indexes field bounds and building bounds with their 2 m margin
into 80 m strips within the current woodland window. A candidate checks its own strip.
The same diagnostic compares tree decisions with the full scan. The woodland log reports
tree placement separately from the combined tree and field work.

This is a bounded visual palette, not live biomass, species succession or ecological grass growth. Tuft repetition,
bare gaps and patch-scale rather than per-root terrain conformance remain visible.

## Gatherable woodland resources

Two additional meshes use the same CC0 scan, source UVs and snow materials. The 60-triangle
fallen limb is one connected bark section from FirA, rotated onto its broad side. The
3,941-triangle standing stem retains FirB's upper leader and complete branch and needle
islands. Prepared sizes and digests are in the manifest. Run the existing preparation and
Unreal import commands above to reproduce all four meshes.

The kernel's local stock query supplies kilograms per hectare for poles and deadwood
separately. The observer samples a 72 m radius around the focus on a stable four-metre
grid. Each resource has its own locations and sampling thresholds, so depletion thins
those locations and replenishment can restore them. Only woody, dry ground outside field
and building bounds qualifies. Fallen limbs follow the terrain slope. The sample masses
(12 kg per stem and 16 kg per limb) control visual density. The kernel tracks stocks by
patch and continues to own all gathering, replenishment and construction consumption.
Mature trees still represent baseline habitat. Individual tree felling and growth remain open.

Grass, mature trees, young stems and fallen limbs use the elevation of the drawn terrain
face at their pivot. The kernel heightfield and habitat still drive PCG sampling, land use
and harvest. The foliage diagnostic compares actual instance transforms with the mesh and
traces a bounded sample against nearby cooked terrain collision. A camera LOD change or a
terrain edit repositions the affected visual populations on the refreshed terrain.

Standing stems can also use the existing CC0 BroadleafA mesh at
reduced height. The same pole stock, four-metre sample and clearance
rules apply. The local woodland fraction, a 13 m variation pattern
and the broadleaf slider determine which roots attempt a wider crown.
The fir remains where the wider crown would overlap water, non-woody
ground, a trail, a building, an earthwork or a cleared field. Both
forms use the seasonal materials and disable whole-tree wind.
No additional assets or stock units are introduced.

## Nearby tree wind — November 5

`unreal/Tools/tree_wind.hlsl` bends the mature fir instances with the kernel downwind
vector, shared by all four surfaces. Two instance values store root elevation and scaled
height; the first metre stays fixed. Maximum horizontal displacement is 45 cm, inside
an explicit 48 cm material bound. Motion fades at camera distances 80–120 m; WPO is
disabled beyond 140 m. The importer hashes this shader with its own source so material
changes cannot silently keep stale assets. Existing tint vertex colors remain untouched.
Loose wood and gatherable stems disable whole-tree WPO while retaining shared weather
materials. No new mesh, source extraction, license, resource stock or per-tree actor.

Native material/instance checks, visible recorded motion, foliage contact and exclusion,
advancing village, winter and save/load pass; see the [M3 record](../../demos/m3/README.md#woodland-follows-the-wind).
The bend is a presentation approximation, not tree biomechanics or branch-level flutter.
