// Presentation only: woodland and river cells are kernel rasters; slope is its heightfield.
// Texture scale is in centimetres; no displacement changes collision or resource state.
// TCE_GROUND_PATCHES
float3 N = normalize(SurfaceNormal);
float2 grassUV = Position.xy / GrassTile;
float2 forestUV = Position.xy / ForestTile;
GroundPatches grassPatches, forestPatches, freshPatches;
grassPatches.Init(grassUV, saturate(GroundPatchBlend));
forestPatches.Init(forestUV, saturate(GroundPatchBlend));
freshPatches.Init(Position.xy / FreshGrassTile, saturate(GroundPatchBlend));
float coverPatch = smoothstep(0.25,0.75,
    0.7*grassPatches.CoverNoise(Position.xy/100.0,7.0) + 0.3*grassPatches.CoverNoise(Position.xy/100.0,23.0));
// Seasonal surface appearance only: the kernel's calendar and regional weather supply
// the inputs. This does not grow, kill, harvest or store an additional plant resource.
float freshVigor = saturate(FreshGroundEnabled) * (1.0-saturate(Dormancy))
    * smoothstep(0.1,0.45,saturate(SoilSaturation)) * smoothstep(3.0,12.0,MeanTemperature);
float freshShare = freshVigor * lerp(0.35,0.85,coverPatch);
float3 rockUV = Position / RockTile;
float2 riverUV = Position.xy / RiverbedTile;
// Texel centres coincide with kernel cell centres. Bilinear filtering gives a one-cell
// transition, with no mip/terrain-LOD widening and no invented water or sediment state.
float riverCell = saturate(Texture2DSample(RiverMask, RiverMaskSampler,
    Position.xy / max(RiverMapSize.xy, 1.0)).r * RiverMaskReady);
// The land-use raster conservatively marks entire cells. Resolve the actual
// channel nearby, retaining the raster as the distant and legacy fallback.
float2 bankUV = (Position.xy-BankRegion.xy)/max(1.,BankRegion.z);
float bankEdge = .5-max(abs(bankUV.x-.5),abs(bankUV.y-.5));
float bankDetail = BankReady * RiverMaskReady * smoothstep(400.,5200.,bankEdge*BankRegion.z);
float2 banks = Texture2DSample(BankMask, RiverMaskSampler, bankUV).rg;
float2 metres = Position.xy*.01;
float grain = .6*grassPatches.CoverNoise(metres,.44) + .4*grassPatches.CoverNoise(metres,1.8);
// Vary the material transition inside the surveyed margin only. The exact
// channel still owns the water surface. Keep dry reaches free of the wet tint.
float bankBars = grassPatches.CoverNoise(float2(metres.x+.38*metres.y,metres.y-.38*metres.x),3.1);
float bankNoise = .50*(grain-.5)+.31*(coverPatch-.5)+.54*(bankBars-.5);
float gravel = smoothstep(.32,.94,banks.r+bankNoise*saturate((1.-banks.r)*3.));
float river = lerp(riverCell,gravel,bankDetail);
float waterContact = bankDetail*smoothstep(.85,1.,banks.g)*river;
float bankDamp = bankDetail*smoothstep(.14,.96,banks.g + bankNoise*saturate(banks.g*3.));
// This bounded cache contains only surveyed kernel trail polylines. The edge fade
// hides the cache boundary; it does not extend, connect or invent paths.
float2 trailUV = (Position.xy - TrailOrigin.xy) / max(TrailExtent, 1.0);
float trailEdge = min(min(trailUV.x, trailUV.y), min(1.0-trailUV.x, 1.0-trailUV.y));
float surveyFade = TrailMaskReady * smoothstep(0.0,3200.0,trailEdge*TrailExtent)
    * (1.-max(river,riverCell));
float trail = Texture2DSample(TrailMask, RiverMaskSampler, trailUV).r * surveyFade;
// Wear is measured over broad cells. Show thinning turf and scattered
// exposed fines without inventing a centreline between survey points.
float2 surveyUV = (Position.xy-WearRegion.xy)/max(1.,WearRegion.z);
float passage = Texture2DSample(WalkWear, RiverMaskSampler, surveyUV).r * surveyFade;
// Only worked kernel platforms, pits and spoil heaps expose soil. This mask does
// not move terrain or imply a deposit, material stock or new hydrology.
float2 earthUV = (Position.xy - EarthworkOrigin.xy) / max(EarthworkExtent, 1.0);
float earthEdge = min(min(earthUV.x, earthUV.y), min(1.0-earthUV.x, 1.0-earthUV.y));
float2 work = Texture2DSample(EarthworkMask, RiverMaskSampler, earthUV).rg * EarthworkMaskReady
    * smoothstep(0.0, 1600.0, earthEdge * EarthworkExtent);
work *= 1.0-max(river,riverCell);
float exposedSoil = max(trail, work.r);
float2 trailSoilUV = Position.xy / FieldSoilTile;
GroundPatches soilPatches;
soilPatches.Init(trailSoilUV, saturate(GroundPatchBlend * WorkedSurfaceDetail));
// Surveyed opacity combines wear with the distance from a traced
// segment. Break the sharp edge within that footprint, even over cut
// yards. Keep the same mask for vegetation exclusions and snow.
float pathPressure = smoothstep(.16,.84,trail);
float ragged = (grain-.5)*.95 + (coverPatch-.5)*.36;
float traffic = saturate(trail*(1.13 + ragged*(1.85-1.33*pathPressure)))*WorkedSurfaceDetail;
float disturbed = work.g*WorkedSurfaceDetail*(1.-traffic);
// Retain the forest floor away from clearance and inside worked plots.
// Exposed grassy edges use the seasonal scans, including their normal
// and roughness, anchored by accepted plants and actual plot distance.
float2 coverUV = (Position.xy - CoverRegion.xy) / max(1., CoverRegion.z);
float inside = CoverRadius - length(coverUV - .5) * CoverRegion.z;
float4 coverData = Texture2DSample(CoverMask, RiverMaskSampler, coverUV);
float coverFade = CoverMaskReady * smoothstep(0., min(CoverRadius*.35, 1600.), inside);
float tufts = coverData.r * coverFade;
float margin = coverData.g;
// A clearing admits light but is not itself a strip of grass. Keep the
// strongest seasonal colour under actual tufts and their soft footprints.
float edgeGrowth = smoothstep(.03,.42,tufts + (grain-.5)*.18);
float verge = smoothstep(.0,.42,margin)*(1.-smoothstep(.71,.96,margin))
    * coverFade * VergeDetail * (1.-max(river,riverCell)) * (1.-exposedSoil);
verge *= saturate(.13 + .28*coverPatch + .81*edgeGrowth + (grain-.5)*.51);
float woodland = saturate(Woodland) * (1.-verge);
float rock = 1.0 - smoothstep(0.55, 0.85, N.z);
float3 weights = pow(abs(N), 4.0);
weights /= max(dot(weights, 1.0), 0.0001);

float3 grassColor = grassPatches.Sample(GrassColor, GrassColorSampler).rgb;
[branch] if (freshVigor > 0.0)
    grassColor = lerp(grassColor, freshPatches.Sample(FreshGrassColor, GrassColorSampler).rgb, freshShare);
float3 grassAverage = lerp(GrassAverage, FreshGrassAverage, freshShare);
float3 forestColor = forestPatches.Sample(ForestColor, GrassColorSampler).rgb;
float3 rockColor = Texture2DSample(RockColor, GrassColorSampler, rockUV.yz).rgb * weights.x
                 + Texture2DSample(RockColor, GrassColorSampler, rockUV.xz).rgb * weights.y
                 + Texture2DSample(RockColor, GrassColorSampler, rockUV.xy).rgb * weights.z;
float3 color = lerp(grassColor, forestColor, woodland);
float distanceFade = smoothstep(5000.0, 18000.0, length(Position - CameraPosition)) * 0.8;
color = lerp(color, lerp(grassAverage, ForestAverage, woodland), distanceFade);
// Dormancy follows the kernel calendar; retain scanned luminance and surface detail.
float luminance = dot(color, float3(0.2126, 0.7152, 0.0722));
color = lerp(color, luminance * float3(1.15, 0.92, 0.58), saturate(Dormancy) * (1.0 - woodland));
color = lerp(color, lerp(rockColor, RockAverage, distanceFade), rock);
float3 riverColor = Texture2DSample(RiverbedColor, GrassColorSampler, riverUV).rgb;
float3 gravelTint = lerp(riverColor, RiverbedAverage, distanceFade*(1.-.37*bankDetail));
gravelTint *= 1. + bankDetail * (.79*(bankBars-.5) + .57*(grain-.5) + .34*(coverPatch-.5));
color = lerp(color, gravelTint, river);
// Break the gravel transition with the existing scanned soil. Only the
// positive-stage channel has the darker, smoother water-contact surface.
float edgeSoil = bankDetail * smoothstep(.02,.59,banks.r+bankNoise*saturate(banks.r*4.)) * (1.-gravel);
exposedSoil = max(exposedSoil,edgeSoil*lerp(.32,.91,grain));
// The same cache holds accepted tufts and proximity to cleared land.
// Blend the cut sward into the scanned soil without adding any earthwork,
// changing water boundaries or treating a field claim as preparation.
float cut = smoothstep(.18,.98,coverData.g + saturate(coverData.g*4.)*((grain-.5)*.57 + (coverPatch-.5)*.32));
cut *= 1.-verge*.91;
float stubble = cut * coverFade * (1.-rock) * (1.-max(river,riverCell)) * (1.-tufts);
exposedSoil = max(exposedSoil, stubble * lerp(.34,.76,grain));
float scuff = smoothstep(.10,.98,passage)*(1.-rock)*(1.-smoothstep(.0,.48,trail))*(1.-work.r)
    * (1.-max(bankDamp,edgeSoil)) * WorkedSurfaceDetail;
// Break a trampled cell into pockets of turf and exposed fines.
// The survey controls coverage, the surface grain controls which
// patches go first. Leave plant roots and traced treads intact.
float packed = smoothstep(.14,.96,passage);
float turf = .68*grain+.32*(1.-coverPatch);
float rubbedPatch = smoothstep(.29,.75,turf+.14*(packed-.5));
float worn = scuff*(.12+.84*rubbedPatch)*(1.-tufts);
// Only compact an entrance where the kernel actually reports passage.
// Wall contact follows installed spans. Keep the surveyed path, water,
// worked cuts and rooted plants in front of this local surface response.
float yard = coverFade * (1.-rock) * (1.-max(river,riverCell)) * (1.-tufts)
    * (1.-max(edgeSoil,bankDamp)) * (1.-work.r) * (1.-trail) * WorkedSurfaceDetail;
float threshold = yard * smoothstep(.01,.62,passage)
    * smoothstep(.02,.83,coverData.a * (1.+.74*(grain-.5)));
float base = yard * (1.-threshold)
    * smoothstep(.04,.98,coverData.b * (.87+.32*grain));
float contact = base * smoothstep(.57,.94,coverData.b);
exposedSoil = lerp(exposedSoil,1.,threshold*.94);
// Retain some organic cover between the treads, even in busy yards.
exposedSoil = lerp(exposedSoil,1.,worn*.71);
// Scanned maps share wrapping/filtering; masks share clamping. Two samplers leave room
// for lighting on SM5. Color decoding and BC5 format still belong to each texture.
float3 trailColor = soilPatches.Sample(FieldSoilColor, GrassColorSampler).rgb;
float3 soil = lerp(trailColor, FieldSoilAverage, distanceFade);
// Deeper cuts break up the organic surface. Use the same patch and fine
// clod pattern for dry colour, damp films and relief, fixed in world space.
float clods = smoothstep(.23,.77,grain*.72+coverPatch*.28);
float mixed = smoothstep(.14,.86,disturbed+(clods-.5)*disturbed);
soil *= lerp(float3(1.,1.,1.),float3(1.48,1.19,.91),mixed);
soil *= 1.+disturbed*(clods-.5)*.62;
color = lerp(color,soil,exposedSoil);
// Low-frequency surface variation breaks repetition, without creating ecological state.
float variation = 0.0;
float amplitude = 0.6666667;
float2 coordinates = Position.xy / 4000.0;
[unroll] for (int octave = 0; octave < 2; ++octave) {
    float2 cell = floor(coordinates);
    float2 blend = frac(coordinates); blend = blend * blend * (3.0 - 2.0 * blend);
    float4 corners = float4(dot(cell, float2(127.1,311.7)), dot(cell+float2(1,0),float2(127.1,311.7)),
                            dot(cell+float2(0,1),float2(127.1,311.7)), dot(cell+1.0,float2(127.1,311.7)));
    corners = frac(sin(corners) * 43758.5453);
    variation += lerp(lerp(corners.x,corners.y,blend.x),lerp(corners.z,corners.w,blend.x),blend.y) * amplitude;
    coordinates = coordinates * 0.31 + 19.7; amplitude *= 0.5;
}
color *= lerp(0.8, 1.2, variation);

// Preserve the pattern of accepted tufts as their masked blades fade at
// 25–65 m. Fade the cache rim and subpixel detail independently. Worked
// ground, rivers, steep rock and the final snow layer take precedence.
float viewDistance = length(Position-CameraPosition);
float distant = smoothstep(2500.,6500.,viewDistance);
float organic = (1.-rock)*(1.-river)*(1.-exposedSoil);
float detail = 1.-smoothstep(14000.,35000.,viewDistance);
float leaf = tufts * organic * detail;
float3 blade = lerp(float3(.54,.76,.32),float3(1.14,.83,.46),saturate(Dormancy));
color *= lerp(float3(1.,1.,1.), blade*(.54+.66*grain), leaf*lerp(.34,.78,distant));
// Retain variation in the scanned sward beyond the local mesh budget.
float patch = (coverPatch-.5)*.34 + (grain-.5)*.55;
color *= 1.+organic*(1.-woodland)*patch*detail*lerp(.35,1.,distant);

// Continue the shape of accepted patches as masked blades thin out.
// Use the sampled footprint itself, including its irregular skirt and
// edge fade. Keep the gradient independent of hard land-use boundaries.
float3 groundDX = ddx(Position), groundDY = ddy(Position);
float pixelCm = max(length(groundDX.xy), length(groundDY.xy));
float2 stemsUV = float2(.8*metres.x-.6*metres.y, .6*metres.x+.8*metres.y);
float stems = grassPatches.CoverNoise(stemsUV,.19) - .5;
float shoulder = smoothstep(.025,.40,tufts);
float cushionCm = 9.0 * tufts + shoulder * (3.4 * (grain-.5) + 2.2 * stems);
groundDX.z += ddx(cushionCm);
groundDY.z += ddy(cushionCm);
float3 crown = cross(groundDX,groundDY);
crown *= rsqrt(max(dot(crown,crown),1.e-10));
crown = dot(crown,N) < 0. ? -crown : crown;
float grassFade = smoothstep(1800.,6000.,viewDistance) * (1.-smoothstep(9.,23.,pixelCm));
float sward = grassFade * organic * (1.-riverCell) * (1.-smoothstep(.78,.99,margin))
    * (1.-.65*woodland) * detail;
float softness = sward * smoothstep(.005,.20,tufts);
// The raised rim catches low light. Keep a darker centre under dense
// plants and let the colour of the dry tips follow the existing season.
float tips = saturate(.32 + stems + .56*(grain-.5));
float3 glint = lerp(float3(.53,.67,.22),float3(.82,.62,.33),saturate(Dormancy));
color *= 1. + softness * (tips*glint - .25*tufts);

float grassRough = grassPatches.Sample(GrassRoughness, GrassColorSampler).r;
[branch] if (freshVigor > 0.0)
    grassRough = lerp(grassRough, freshPatches.Sample(FreshGrassRoughness, GrassColorSampler).r, freshShare);
float forestRough = forestPatches.Sample(ForestRoughness, GrassColorSampler).r;
float rockRough = Texture2DSample(RockRoughness, GrassColorSampler, rockUV.yz).r * weights.x
                + Texture2DSample(RockRoughness, GrassColorSampler, rockUV.xz).r * weights.y
                + Texture2DSample(RockRoughness, GrassColorSampler, rockUV.xy).r * weights.z;
float riverRough = Texture2DSample(RiverbedRoughness, GrassColorSampler, riverUV).r;
Roughness = clamp(lerp(lerp(lerp(grassRough, forestRough, woodland), rockRough, rock), riverRough, river), 0.45, 1.0);

float trailRough = soilPatches.Sample(FieldSoilRoughness, GrassColorSampler).r;
Roughness = lerp(Roughness, clamp(trailRough, 0.55, 1.0), exposedSoil);

// Regional daily weather, not local pond depth or a new water balance. Root-zone
// saturation supports a restrained porous-ground response; daily precipitation
// adds sheen on exposed mineral surfaces only in clearly above-freezing weather.
// These are presentation curves, not an inference that it is raining this instant.
float damp = smoothstep(0.25, 0.9, saturate(SoilSaturation));
float rain = saturate(PrecipitationMm / 10.0) * smoothstep(0.0, 5.0, MeanTemperature);
float organicWet = max(damp, rain);
float mineral = max(rock, river);
float wet = lerp(organicWet, rain, mineral);
float darkening = lerp(lerp(0.24, 0.38, woodland), 0.28, mineral);
color *= 1.0 - wet * darkening;
// Retain scanned microstructure; neither soil nor rock becomes a mirror.
float wetRoughness = lerp(lerp(0.7, 0.6, woodland), 0.45, mineral);
Roughness = lerp(Roughness, min(Roughness, wetRoughness), wet);
// A worn centre loses its loose clods. Pale dry fines darken under rain.
float film = max(rain,damp*.55);
// Broken aggregates and fine sediment on worked soil and close-cut yards.
// Keep the signal in world space and fade before clods become subpixel.
// This varies the optical response only. It does not add standing water.
float earth = saturate(max(work.r,stubble)) * (1.-trail) * (1.-rock)
    * (1.-max(river,riverCell)) * (1.-max(bankDamp,edgeSoil)) * WorkedSurfaceDetail;
float reliefFade = earth * (1.-smoothstep(3.,12.,pixelCm)) * (1.-smoothstep(2400.,6800.,viewDistance));
float crumbs = smoothstep(.18,.82,.47*(stems+.5)+.33*grain+.20*trailRough);
float high = smoothstep(.23,.78,.68*crumbs+.32*clods);
float fines = (1.-high) * film * smoothstep(0.,5.,MeanTemperature);
float breakup = reliefFade * (.52+.48*mixed);
color *= 1.+breakup*((high-.42)*float3(.57,.47,.37) - .42*fines);
Roughness = lerp(Roughness,lerp(.84,.34,fines),breakup);
// Perturb the light-facing surface by the gradient of the same aggregates.
// Differentiate before masking so no ridge appears at land-use boundaries.
float heightCm = 1.55*crumbs+.86*clods;
float3 dirtDX = ddx(Position), dirtDY = ddy(Position);
dirtDX.z += ddx(heightCm);
dirtDY.z += ddy(heightCm);
float3 dirt = cross(dirtDX,dirtDY);
dirt *= rsqrt(max(dot(dirt,dirt),1.e-10));
dirt = dot(dirt,N)<0. ? -dirt : dirt;
// Repeated passage consolidates the middle and leaves loose, darker
// aggregates toward the shoulders. Reuse the soil scan and world-space
// clods. A broad shallow hollow changes shading only, never walking or
// collision. Suppress relief near water, rock and the texture boundary.
float treadFade = (1.-max(rock,max(edgeSoil,bankDamp))) * (1.-waterContact)
    * (1.-smoothstep(7.,23.,pixelCm)) * (1.-smoothstep(9000.,18000.,viewDistance));
float packing = smoothstep(.19,.90,trail + .20*(grain-.5) + .13*stems);
float loose = 1.-packing;
float grit = (crumbs-.5)*.77 + (grain-.5)*.64 + .26*stems;
float treadDetail = traffic*treadFade;
// Broad wear lacks the sharp depression and shoulders of a traced path.
// Light dry fines collect across well-used ground. Keep the loose
// clods darker and coarser. Only the traced trail below has a centre.
float abrasion = packed*(.28+.72*rubbedPatch);
float3 rubbed = soil * lerp(float3(.92,.88,.77),float3(1.92,1.58,1.17),abrasion);
rubbed *= 1.+treadFade*(.88-.54*abrasion)*grit;
color = lerp(color,rubbed*(1.-.68*film),worn*.86);
Roughness = lerp(Roughness,lerp(.86-.16*abrasion,.49-.11*abrasion,film),worn);
float wearRelief = worn*treadFade*(1.-.75*abrasion)*(1.-.57*film);
float3 tread = lerp(soil,FieldSoilAverage,.23)*float3(1.85,1.61,1.32);
tread *= 1.+treadFade*(grit*(.46+.66*loose) - .39*loose + .12*packing);
float darkFines = saturate(film*(.66+.34*packing+.28*(1.-crumbs)));
color = lerp(color,tread*(1.-.76*darkFines),traffic*.88);
Roughness = lerp(Roughness,lerp(.83-.15*packing,.42-.09*packing,darkFines),traffic*.86);
float trackCm = (.8+1.9*loose)*crumbs - 4.6*packing;
float3 trackDX = ddx(Position), trackDY = ddy(Position);
trackDX.z += ddx(trackCm);
trackDY.z += ddy(trackCm);
float3 packedSoil = cross(trackDX,trackDY);
packedSoil *= rsqrt(max(dot(packedSoil,packedSoil),1.e-10));
packedSoil = dot(packedSoil,N)<0. ? -packedSoil : packedSoil;
// Loose aggregates beside the wall give way to smooth packed fines
// underfoot. Only the directional light response changes with relief.
float yardGrain = saturate(.60*crumbs+.40*grain);
float3 finesColor = lerp(soil,FieldSoilAverage,.29)*float3(2.11,1.72,1.28);
color = lerp(color,finesColor*(1.-.71*film)*(1.+.46*grit),threshold*.94);
color *= 1.-base*(.22+.31*(1.-yardGrain)+.11*film)-.32*contact;
Roughness = lerp(Roughness,lerp(.72,.34,film),threshold);
float skirtCm = coverData.b*(1.6+3.6*yardGrain)-coverData.a*passage*2.3;
float3 yardDX = ddx(Position), yardDY = ddy(Position);
yardDX.z += ddx(skirtCm);
yardDY.z += ddy(skirtCm);
float3 yardN = cross(yardDX,yardDY);
yardN *= rsqrt(max(dot(yardN,yardN),1.e-10));
yardN = dot(yardN,N)<0. ? -yardN : yardN;
// Break up the bright soil outline. Damp gravel grades into duller exposed
// sediment along the cached distance ramp. Leave the far raster untouched.
color *= 1. - edgeSoil * (.18 + .29*grain);
color *= 1. - bankDamp * (.31-.13*wet);
color *= 1. - waterContact * (.37-.11*wet);
Roughness = lerp(Roughness,min(Roughness,.59),bankDamp);
Roughness = lerp(Roughness,lerp(.37,.53,grain),waterContact);

// Normal textures use BC5: reconstruct Z rather than reading its absent blue channel.
float2 grassXY = grassPatches.Sample(GrassNormal, GrassColorSampler).rg;
[branch] if (freshVigor > 0.0)
    grassXY = lerp(grassXY, freshPatches.Sample(FreshGrassNormal, GrassColorSampler).rg, freshShare);
float2 groundXY = lerp(grassXY,
                      forestPatches.Sample(ForestNormal, GrassColorSampler).rg, woodland) * 2.0 - 1.0;
float3 groundNormal = normalize(float3(groundXY + N.xy, sqrt(saturate(1.0-dot(groundXY,groundXY))) * N.z));
float2 nx = Texture2DSample(RockNormal, GrassColorSampler, rockUV.yz).rg * 2.0 - 1.0;
float2 ny = Texture2DSample(RockNormal, GrassColorSampler, rockUV.xz).rg * 2.0 - 1.0;
float2 nz = Texture2DSample(RockNormal, GrassColorSampler, rockUV.xy).rg * 2.0 - 1.0;
float3 rockNormal = normalize(
    float3(sqrt(saturate(1.0-dot(nx,nx))) * N.x, nx + N.yz) * weights.x
  + float3(ny.x + N.x, sqrt(saturate(1.0-dot(ny,ny))) * N.y, ny.y + N.z) * weights.y
  + float3(nz + N.xy, sqrt(saturate(1.0-dot(nz,nz))) * N.z) * weights.z);
Normal = normalize(lerp(groundNormal, rockNormal, rock));
float2 riverXY = Texture2DSample(RiverbedNormal, GrassColorSampler, riverUV).rg * 2.0 - 1.0;
float3 riverNormal = normalize(float3(riverXY + N.xy, sqrt(saturate(1.0-dot(riverXY,riverXY))) * N.z));
Normal = normalize(lerp(Normal, riverNormal, river));
float2 trailXY = soilPatches.Sample(FieldSoilNormal, GrassColorSampler).rg * 2.0 - 1.0;
trailXY *= (1.+mixed*.30)*(1.-max(threshold*.77,max(traffic*.68,worn*.43)));
float3 trailNormal = normalize(float3(trailXY + N.xy, sqrt(saturate(1.0-dot(trailXY,trailXY))) * N.z));
Normal = normalize(lerp(Normal, trailNormal, exposedSoil));
Normal = normalize(lerp(Normal, N, distanceFade));
Normal = normalize(Normal + (dirt-N) * max(breakup*(1.-.65*fines),wearRelief));
Normal = normalize(Normal + (packedSoil-N)*treadDetail*(1.-.48*darkFines));
Normal = normalize(Normal + (yardN-N)*max(base,threshold)*treadFade);
Normal = normalize(lerp(Normal, crown, softness*.77));
Roughness = lerp(Roughness, lerp(.9,.76,organicWet), softness);

float3 snowBase = color, snowUp = N;
float snowWear = saturate(traffic + .36*disturbed);
float snowEdge = max(.6*river,waterContact);
// TCE_GROUND_SNOW
