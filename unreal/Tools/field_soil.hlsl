// TCE_GROUND_PATCHES
// A shared scan scale and phase across terrain triangles and clip boundaries.
float2 uv = Position.xy / FieldSoilTile;
GroundPatches earth;
earth.Init(uv, saturate(GroundPatchBlend));
float3 soil = earth.Sample(FieldSoilColor, FieldSoilColorSampler).rgb;
float grit = earth.Sample(FieldSoilRoughness, FieldSoilRoughnessSampler).r;
float2 bumps = earth.Sample(FieldSoilNormal, FieldSoilNormalSampler).rg * 2.0 - 1.0;
float3 up = normalize(SurfaceNormal);
float fade = smoothstep(5000.0, 18000.0, distance(Position, CameraPosition));
// Prepared earth is freshly turned. Sown, reaped and resting ground settle back.
// This is surface relief only. No extra soil water, crop rows or displaced vertices.
float stage = round(FieldWater.y);
// Reveal the actual terrain through the last tufts at the worked perimeter.
// The mask only cuts inward. Never move the harvest front or planting sites.
float2 inward = min(Plot,1.0-Plot);
float edge = min(inward.x,inward.y);
float2 metres = Position.xy * .01;
float verge = .48 * earth.CoverNoise(metres,.19) + .32 * earth.CoverNoise(metres,.73)
            + .20 * earth.CoverNoise(metres,2.7);
float width = min(Harvest.y,stage == 0.0 ? .045 : .025);
Worked = step(width * saturate(2.3*verge-.68),edge);
float loose = stage == 1.0 ? 1.0 : stage == 2.0 ? 0.65 : stage == 3.0 ? 0.30 : 0.0;
float patch = 0.65 * earth.CoverNoise(Position.xy/100.0, 1.75)
            + 0.35 * earth.CoverNoise(Position.xy/100.0, 8.0) - 0.5;
bumps *= 1.0 + loose * 0.28;
float3 detail = normalize(float3(bumps + up.xy, sqrt(saturate(1.0 - dot(bumps, bumps))) * up.z));
float wet = smoothstep(0.25, 0.90, saturate(FieldWater.x));
soil = lerp(soil, FieldSoilAverage, fade) * (1.0 - 0.30 * wet);
soil *= 1.0 - 0.17 * loose + patch * (0.40 + 0.20 * wet);
// Fallow land has no standing or cut crop. Let irregular pockets of
// the underlying terrain show through a settled, weathered margin.
// Use the existing bounded verge and keep the cleared area unchanged.
float fallow = stage == 0.0 ? 1.0 : 0.0;
float perimeter = 1.0 - smoothstep(0., max(.00001, Harvest.y*4.5), edge);
float apron = fallow * perimeter;
float weathered = saturate(.48 + 1.36*patch + .82*(verge-.5));
if (stage == 0.0)
    Worked *= step(apron*(.24 + .52*weathered), verge);
// As individual leaves become subpixel, retain a share of standing canopy colour
// on the field below. Trace the cut front in plot coordinates, never in screen space.
float growth = saturate(CropState.x);
float supply = saturate(CropState.y);
float standing = stage == 2.0 ? step(0.0, Harvest.x) : 0.0;
float cover = standing * smoothstep(0.0, 0.40, growth) * lerp(0.70, 1.0, supply);
float distant = smoothstep(1200.0, 5200.0, distance(Position, CameraPosition));
// Short cut ends disappear first at distance. Carry their dry colour only
// behind the kernel cut front, or over a reaped plot, until it changes stage.
float cut = stage == 3.0 ? 1.0 : stage == 2.0 ? 1.0-standing : 0.0;
float3 straw = float3(.38,.235,.083) * (1.0 - .30*wet);
// Broken ends lie across the worked soil. Limit each fragment to its
// cell, filter by the projected footprint and fade to a broad straw tint.
// Only the part already cut receives this finish. Sheaves stay in the
// kernel's household account.
float pixelM = .01 * max(length(ddx(Position.xy)), length(ddy(Position.xy)));
float litter = 0.0;
[branch] if (cut > 0.0 && pixelM < .085) {
    float2 rotatedPlot = float2(.8*metres.x+.6*metres.y,.8*metres.y-.6*metres.x);
    // Mix loose fragments with locally aligned handfuls of straw.
    float drift = earth.CoverNoise(rotatedPlot,.68);
    float density = saturate(1.75*drift + .82*patch - .21);
    [unroll] for (int layer=0; layer<2; ++layer) {
        float2 p = layer==0 ? rotatedPlot/.27 : (metres+float2(2.4,3.1))/.17;
        int2 cell = int2(floor(p));
        float2 r = earth.Offset(cell);
        float2 scatter = earth.Offset(cell+int2(13,61));
        float2 d = frac(p) - .5 - .28*(scatter-.5);
        float2 direction = r-.5 + float2(drift-.5,.18)*(layer==0 ? 1.35 : .3);
        float2 axis = direction * rsqrt(max(dot(direction,direction),1.e-8));
        float along = abs(dot(d,axis));
        float across = abs(dot(d,float2(-axis.y,axis.x)));
        float w = max(.012,pixelM*(layer==0 ? 2.0 : 3.2));
        float lengthCell = .15+.20*r.y;
        float stalk = (1.0-smoothstep(.56*lengthCell,lengthCell,along)) *
            (1.0-smoothstep(0.,.026+w,across)) * (.026/(.026+w));
        litter += stalk * smoothstep(scatter.x-.45,scatter.x+.21,density);
    }
    litter *= 1.0-smoothstep(.035,.085,pixelM);
}
float fragments = saturate(litter * (1.38 + .92*patch));
soil = lerp(soil,straw,cut*distant*(.28+.16*patch));
soil = lerp(soil,straw*float3(1.32,1.31,1.20),fragments);
float3 leaf = lerp(float3(0.25,0.225,0.075), float3(0.12,0.27,0.045), supply);
float3 canopy = lerp(leaf, float3(0.55,0.34,0.07), saturate((growth-0.70)/0.30));
// Continue the standing crop's broad light and shade beyond the leaf LOD.
float light = earth.CoverNoise(metres, 6.4) - .5;
float tuft = earth.CoverNoise(metres, 1.25) - .5;
canopy *= 1.0 + light * float3(.90,.58,.32) + tuft*.38;
// Match the thinning stand at the planted perimeter. The underlying
// worked earth and the step at the cut front stay where they are.
// Leaves overlap more as the stand grows and its seasonal needs are met.
float fringe = saturate(perimeter * (1.05 + .85*tuft - .65*light));
float opening = fringe * (1.0 - .28*supply);
float gaps = saturate(.44 - .52*tuft - .58*light + .68*patch);
float closure = smoothstep(.12,.82,growth) * supply;
float thin = gaps * lerp(.64,.12,closure);
float canopyWeight = cover * lerp(.08,.84,distant) * (1.-opening) * (1.-thin);
canopy *= lerp(float3(1.,1.,1.),float3(1.25,.74,.60)*(1.+tuft*.46),opening);
soil = lerp(soil, canopy * (0.64 + patch*0.27), canopyWeight);
// Where the canopy replaces subpixel leaves, soil ridges should no
// longer catch the sun through it. Derive a broad lighting normal from
// the same world-space stand variation. Differentiate before applying
// the harvest mask so the cut never creates a bright vertical lip.
// Fine changes in reflected light should read as clumps of stems
// rather than the much larger clods beneath them. Rotate the two
// noise grids and fade each before its wavelength becomes subpixel.
float3 dx = ddx(Position), dy = ddy(Position);
float footprint = max(length(dx.xy), length(dy.xy));
float2 grainUV = float2(.8*metres.x + .6*metres.y, .8*metres.y - .6*metres.x);
float heads = (earth.CoverNoise(grainUV, .34) - .5) * (1.0 - smoothstep(11., 26., footprint));
float blades = (earth.CoverNoise(float2(grainUV.y, -grainUV.x) + .4*metres, .16) - .5)
    * (1.0 - smoothstep(5., 13., footprint));
// Break up smooth exposed plots at the scale of clods and low swales.
// No furrow direction or planted rows are implied. Wetter soil shows
// stronger contrast in the hollows. Keep the pattern fixed to the ground.
float hollow = .65*light + .35*tuft;
float exposed = fallow * (1.0 - smoothstep(14., 38., footprint));
float settledCm = 3.1*hollow + 2.6*tuft + 1.35*heads + .64*blades;
float3 settledFace = cross(dx + float3(0,0,ddx(settledCm)), dy + float3(0,0,ddy(settledCm)));
float3 settledNormal = settledFace * rsqrt(max(1.e-10, dot(settledFace,settledFace)));
settledNormal = dot(settledNormal,up)<0. ? -settledNormal : settledNormal;
detail = normalize(detail + (settledNormal-up)*exposed);
float mottling = (.34+.28*wet)*hollow + .29*tuft + .27*heads + .21*blades;
soil *= 1.0 + exposed*mottling;
soil *= lerp(float3(1,1,1),float3(1.01,.92,.72),apron*weathered);
float heightCm = 6.0 * light + 2.8 * tuft + 2.2 * heads + 1.25 * blades;
soil *= 1.0 + canopyWeight * (.24 * heads + .31 * blades);
dx.z += ddx(heightCm);
dy.z += ddy(heightCm);
float3 face = cross(dx,dy);
float3 standNormal = face * rsqrt(max(dot(face,face), 1.e-10));
standNormal = dot(standNormal,up) < 0.0 ? -standNormal : standNormal;
float shelter = smoothstep(0.0, .80, canopyWeight);
detail = lerp(detail, standNormal, shelter);
Normal = normalize(lerp(detail, up, fade));
Roughness = lerp(lerp(grit, min(grit, 0.60), wet), 0.90, shelter);
Roughness = lerp(Roughness,.86-.14*wet,fragments);
float3 snowBase = soil, snowUp = up;
float snowWear = 0., snowEdge = 0.;
// TCE_GROUND_SNOW
