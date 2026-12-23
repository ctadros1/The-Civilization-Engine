// Roof UVs follow the course and slope. Instance scales derive from rendered dimensions.
// A partially covered bay can span less than one scanned tile. Keep
// fibres at their physical scale while the edge advances along the ridge.
float2 uv = UV * float2(max(UTiles,.00001), max(VTiles,1.0));
// A working panel uses six equal lifts, numbered uphill from one.
// FBX V runs downhill. Keep physical scale and phase when a finished
// panel replaces the lifts. End grain has its own thickness coordinates.
// Negative shape stores the thickness in tiles for pitched panels.
// The return and cut ends have separate UV charts in the same mesh.
bool pitched = RoofShape < 0;
bool cutEnd = pitched && UV.x > 5;
bool side = pitched && UV.x > 2 && !cutEnd;
if (side) uv.x = (UV.x - 3.0) * -RoofShape;
else if (cutEnd) uv = float2((UV.x - 6.0) * UTiles, UV.y * -RoofShape);
float slopeV = UV.y;
if (pitched && Course > .5 && !cutEnd) {
    slopeV = (6. - round(Course) + UV.y) / 6.;
    uv.y = slopeV * VTiles;
}
if (!side) uv.x += UOffset;
// Cones share one azimuth across all wedges. Crossfade between whole
// repeats as the circumference shrinks, without twisting the fibres.
bool cone = abs(RoofShape - 1.0) < .25;
float turn = UV.x + UOffset;
float repeats = log2(max(1.0, UTiles * saturate(UV.y)));
float bands = exp2(floor(repeats));
float blend = cone ? smoothstep(.12,.88,frac(repeats)) : 0;
float2 atlas = cone ? float2(turn,uv.y) : uv;
float2 factor = float2(cone ? bands : 1,1);
uv = atlas * factor;
// V increases downhill after FBX import. Stagger the tips on successive lifts.
float lift = slopeV * (RoofShape > 1.5 || cutEnd ? 2.0 : 12.0);
float resolve = 1.0 - smoothstep(.04,.22,fwidth(atlas.x)*factor.x);
// Shift the cut line over neighbouring bundles. World coordinates keep
// the shift continuous at wedge joins and when progress becomes a full roof.
GroundPatches straw;
float2 metres = Position.xy * .01;
float footprint = max(fwidth(metres.x), fwidth(metres.y));
float clump = (straw.CoverNoise(metres, .29) - .5)
            * (1.0 - smoothstep(.06, .24, footprint));
float patch = (straw.CoverNoise(metres, .93) - .5)
            * (1.0 - smoothstep(.25, .85, footprint));
float phase = ((cone ? turn*round(UTiles) : uv.x) + .32 * clump + .51 * patch) * 6.2831853;
float tuft = sin(phase * 3.0 + 2.1 * lift) * .58
           + sin(phase * 7.0 - 1.7 * lift) * .27
           + sin(phase + .9 * lift) * .15;
float edge = frac(lift + .14 * tuft * resolve + .56 * clump + .27 * patch);
float liftWidth = fwidth(lift);
float detail = 1.0 - smoothstep(.10,.48,liftWidth);
float shade = smoothstep(.70,.99,edge) * smoothstep(.0,.09,1.0-edge);
float tips = (1.0-smoothstep(.03,.20,edge))*smoothstep(.0,.04,edge);
uv.y += tuft * .034 * resolve + .16 * clump + .12 * patch;
// Differentiate the unscaled coordinate. An implicit derivative across
// a change of band would choose the coarsest mip and leave a ring.
atlas.y = uv.y;
float2 dx = ddx(atlas)*factor;
float2 dy = ddy(atlas)*factor;
// On a broad flat slope the same handful of stems used to repeat
// every 54 cm. Choose translations in world space so adjacent bays
// agree even as a partial panel grows. Preserve the fibre direction
// and the original gradients. Cones use their circumference blend.
float3 color;
float2 normalXY;
float rough;
[branch] if ((pitched && !side && !cutEnd) || RoofShape > 2.5) {
    straw.Init(metres * 1.14, 1.0);
    straw.UV = uv; straw.DX = dx; straw.DY = dy;
    color = straw.Sample(Color,ColorSampler).rgb;
    normalXY = straw.Sample(NormalMap,NormalMapSampler).rg;
    rough = straw.Sample(RoughMap,RoughMapSampler).r;
} else {
    color = Texture2DSampleGrad(Color,ColorSampler,uv,dx,dy).rgb;
    normalXY = Texture2DSampleGrad(NormalMap,NormalMapSampler,uv,dx,dy).rg;
    rough = Texture2DSampleGrad(RoughMap,RoughMapSampler,uv,dx,dy).r;
}
if (blend > 0) {
    float2 twice = float2(2,1);
    color = lerp(color,Texture2DSampleGrad(Color,ColorSampler,uv*twice,dx*twice,dy*twice).rgb,blend);
    normalXY = lerp(normalXY,Texture2DSampleGrad(NormalMap,NormalMapSampler,uv*twice,dx*twice,dy*twice).rg,blend);
    rough = lerp(rough,Texture2DSampleGrad(RoughMap,RoughMapSampler,uv*twice,dx*twice,dy*twice).r,blend);
}
// Pale broken ends above a narrow shadow. Retain the original fibre normals.
color *= float3(1.62,1.38,1.08) * (1.0 + (pitched ? .10 : .19) * tuft * resolve)
       * (1.0 + detail * (.18 * tips - .29 * shade) + .22 * patch + .13 * clump);
// The ends of the stems are paler and scatter the light diffusely.
if (cutEnd) color = lerp(color, float3(.38,.24,.10),.21);
float loss = saturate(Loss);
float luminance = dot(color,float3(0.2126,0.7152,0.0722));
// Preserve scanned fibres as condition changes instead of replacing them with a flat tint.
color = lerp(color, luminance*float3(.62,.59,.51), loss*.8);
// The kernel reports condition for the covering, without naming individual
// damaged reeds. Let exposed ends grey first. Use the same world-space
// patches and courses as the scan so the pattern stays put during repair.
// Keep the mean darkening at distance when individual tips disappear.
float exposure = saturate(.46 + .72*patch + .55*clump
                          + detail*(.26*tips + .16*shade)
                          + .18*(saturate(slopeV)-.5));
float patina = (1.0 - exp2(-8.0*loss)) * smoothstep(.08,.79,exposure);
float3 weathered = lerp(color, luminance*float3(.81,.82,.76), .78);
color = lerp(color, weathered * (.60 - .19*detail*shade), patina);
normalXY = normalXY*2.0-1.0;
normalXY.y += .11 * detail * (tips - shade);
if (cone) {
    // Follow tapering sheaves down the pitch. The unit circle keeps the
    // field continuous between working sectors and around the closing seam.
    float a = turn * 6.2831853;
    float radius = UTiles * (.54 / 6.2831853);
    float t = saturate(slopeV);
    float2 outward = float2(cos(a), -sin(a));
    // Recover a common origin along each radial run. Allow a little of
    // the roof relief to move the edges of a bundle between courses.
    float2 centre = metres - outward * (radius * t);
    float2 arc = centre + outward * (radius * (.69 + .13 * t));
    float visible = smoothstep(.12, .48, t) *
                    (1.0 - smoothstep(.055, .25, footprint / max(.25, t)));
    float sheaf = straw.CoverNoise(arc, .29) - .5;
    float bed = straw.CoverNoise(centre, 3.1) - .5;
    float fade = 1.0 - smoothstep(.25, 1.2, footprint);
    float groove = smoothstep(.08, .39, -sheaf);
    // The mesh has twelve folds. Filter the broad side of each fold
    // independently of the individual cut ends, using its slant length.
    float run = max(.0001, .54 * VTiles);
    float pitchSin = sqrt(saturate(1.0 - (radius / run) * (radius / run)));
    float course = run / 12.0;
    float overlap = saturate(.16 / max(.01,course));
    float softFold = cos(6.2831853 * (lift + .38 * clump + .24 * patch + .10));
    float foldFilter = 1.0 - smoothstep(.23,.65,liftWidth);
    // Break up the shadow where the ends get thin. A uniform
    // crease makes adjacent roofs look like a stack of hoops.
    float fold = softFold * foldFilter * (.027 + .105 * overlap)
               * saturate(.67 + .87 * patch - .58 * clump);
    // Broader groups of bundles stay legible after individual grooves
    // fall below pixel size. Fade the converging runs into the crown.
    float swath = straw.CoverNoise(arc, .61) - .5;
    float broad = fade * smoothstep(.09,.35,t) *
                  (1.0 - smoothstep(.16,.52,footprint / max(.20,t)));
    float exposed = visible * (.65 * sheaf - .24 * groove)
                  + broad * (.47 + .34 * pitchSin) * swath;
    float bleach = fade * bed * (1.0 - .6 * loss);
    color *= (1.0 + exposed) * (1.0 - fold) *
             (1.0 + bleach * float3(1.19,.78,.29));
    normalXY.x += visible * sheaf * .34 + broad * swath * .23;
    normalXY.y -= .44 * fold;
}
if (pitched && !side && !cutEnd) {
    // Unlike the scan, noise does not repeat after one tile. Project
    // along the ridge in world metres so a new bay never resets it.
    float2 ridge = float2(-SurfaceNormal.y,SurfaceNormal.x);
    ridge *= rsqrt(max(dot(ridge,ridge),.0001));
    float2 fibres = float2(dot(metres,ridge)/.54 + .06*clump + .09*patch, uv.y*.10);
    float resolved = 1.-smoothstep(.008,.055,fwidth(fibres.x));
    float bundle = straw.CoverNoise(fibres,.074);
    float streak = straw.CoverNoise(fibres,.019);
    float indent = smoothstep(.54,.93,bundle*.66+streak*.34);
    float broken = .55+.45*straw.CoverNoise(metres,.12);
    color *= 1.+resolved*broken*(.36*(streak-.5)-.47*indent+.18*(.5-bundle));
    normalXY.x += resolved*broken*((bundle-.5)*.32+(streak-.5)*.22);
}
Normal = normalize(float3(normalXY,sqrt(saturate(1.0-dot(normalXY,normalXY)))));
Roughness = clamp(rough+.12*patina,.65,1.0);
// Shared exposed-fuel moisture from the kernel, not an individual roof water balance.
// Porous fibres darken and become moderately smoother; snow covers this response below.
float wet = smoothstep(.08,.35,FuelMoisture);
color *= lerp(1.0,.72,wet);
Roughness = lerp(Roughness,max(.5,Roughness*.75),wet);
// The kernel snow line gates the coating. Steep fibres catch less,
// with broken exposed patches where the slope only just holds snow.
// Keep accumulation independent of the repeating UVs, especially at
// the narrow end of a cone where many fibres converge into one pixel.
float upward = SurfaceNormal.z * rsqrt(max(dot(SurfaceNormal,SurfaceNormal),.0001));
float fleck = (straw.CoverNoise(metres, .065) - .5)
            * (1.0 - smoothstep(.012, .06, footprint));
float retention = smoothstep(.15, .86, upward + .28 * patch + .21 * clump
                            + .17 * fleck) * smoothstep(.02, .24, upward);
float snow = smoothstep(-25.0,25.0,Position.z-SnowLine) * retention;
Normal = normalize(lerp(Normal,float3(0,0,1),snow*.8));
Roughness = lerp(Roughness,.9,snow);
return lerp(color,float3(.82,.86,.90),snow);
