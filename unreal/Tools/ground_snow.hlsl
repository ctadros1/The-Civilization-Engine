// One world-space finish for terrain and field meshes. The valley measurement
// modulates texture only. Uplands can stay covered with a bare valley floor.
[branch] if (SnowLine > 1.e9) return snowBase;
float snowCover = smoothstep(-25.,25.,Position.z-SnowLine) * smoothstep(.45,.9,snowUp.z);
float snowPack = smoothstep(5.,42.,ValleySnowMm);

// Differentiate the smooth relief before applying any trail or bank mask.
// This keeps sharp land-use boundaries from producing vertical highlights.
GroundPatches snowSampler;
float2 snowUV = float2(.92*metres.x + .39*metres.y, .92*metres.y - .39*metres.x);
float snowBroad = snowSampler.CoverNoise(snowUV,6.7) - .5;
float snowRoll = snowSampler.CoverNoise(metres + .4*snowUV.yx,1.24) - .5;
float snowRidge = snowSampler.CoverNoise(snowUV*float2(.52,1.),.31) - .5;
float snowFleck = snowSampler.CoverNoise(metres - .27*snowUV.yx,.106) - .5;
float3 snowDX = ddx(Position), snowDY = ddy(Position);
float snowPixel = max(length(snowDX.xy),length(snowDY.xy));
float4 snowFilter = 1. - smoothstep(float4(180.,35.,8.,3.),float4(480.,90.,22.,8.),snowPixel);
float4 snowBands = float4(snowBroad,snowRoll,snowRidge,snowFleck);
float4 snowHeight = float4(17.,7.,2.7,1.1) * snowFilter * (1.-.74*snowWear) * (.8+.4*snowPack);
snowDX.z += dot(ddx(snowBands),snowHeight);
snowDY.z += dot(ddy(snowBands),snowHeight);
float3 snowFace = cross(snowDX,snowDY);
snowFace *= rsqrt(max(dot(snowFace,snowFace),1.e-10));
snowFace = dot(snowFace,snowUp)<0. ? -snowFace : snowFace;

float snowLight = saturate(.52 + dot(snowBands*snowFilter,float4(.76,.50,.36,.24)));
float3 snowTint = lerp(float3(.43,.51,.61),float3(.86,.89,.91),snowLight);
float snowScuff = saturate(snowWear*.81 + snowEdge*.75);
float snowOpacity = 1. - (1.-.55*snowPack) * (.18*(1.-snowLight) + snowScuff*.76);
Normal = normalize(lerp(Normal,snowFace,snowCover*snowOpacity*.92));
Roughness = lerp(Roughness,.88-.27*snowScuff,snowCover*snowOpacity);
return lerp(snowBase,snowTint,snowCover*snowOpacity);
