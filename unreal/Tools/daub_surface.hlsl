// TCE_GROUND_PATCHES
// Project in metres along each face. Sills, jambs and growing coats share
// the same coordinates regardless of their changing dimensions and pivots.
float3 n = normalize(SurfaceNormal);
float3 axis = abs(n.z) > .99 ? float3(0,1,0) : float3(0,0,1);
float3 along = normalize(cross(axis,n));
float3 down = cross(along,n);
float2 face = float2(dot(Position,along),dot(Position,down));
GroundPatches clay;
// Reuse the grain of the earth scan at finer scale for worked material.
clay.Init(face / (FieldSoilTile * .32), 1.0);
float3 grain = clay.Sample(FieldSoilColor,FieldSoilColorSampler).rgb / FieldSoilAverage;
float2 bumps = clay.Sample(FieldSoilNormal,FieldSoilNormalSampler).rg*2.0-1.0;
float grit = clay.Sample(FieldSoilRoughness,FieldSoilRoughnessSampler).r;
float2 metres = face * .01;
float patch = clay.CoverNoise(metres * float2(.78,1.28),.38);
float fleck = clay.CoverNoise(metres,.066);
float wear = smoothstep(.0,.85,saturate(Loss));
float scuff = smoothstep(.68,1.0,wear*.65 + patch*.47 + fleck*.31);
float3 dry = lerp(float3(.34,.207,.111),float3(.49,.359,.229),.68*patch+.32*fleck);
dry *= lerp(1.0,clamp(grain,.32,1.68),.48+.37*scuff);
dry *= 1.0-.28*scuff;

// Worked earth has broad overlapping strokes and small dragged grains.
// Use face coordinates so separately built patches join as the coat rises.
// Fade sub-pixel relief before grazing angles and distance turn it into noise.
float pixelCm = max(length(ddx(face)),length(ddy(face)));
float closeDetail = 1.0-smoothstep(.32,1.3,pixelCm);
float2 strokeUV = float2(metres.x,metres.y+.032*patch+.013*fleck);
float stroke = clay.CoverNoise(strokeUV*float2(.23,1.55),.055);
float sweep = clay.CoverNoise(strokeUV*float2(.18,2.3),.026);
float worked = (stroke-.5)*.63+(sweep-.5)*.37;
float2 cell = face/6.5;
float2 seed = clay.Offset(int2(floor(cell)));
float2 delta = frac(cell)-.5-(seed-.5)*.43;
float2 dir = normalize(float2(1.,(frac(seed.x*19.)-.5)*2.6));
float2 across = float2(-dir.y,dir.x);
float groove = dot(delta,across);
float run = abs(dot(delta,dir));
float lengthMask = 1.-smoothstep(.045,.10+.16*seed.y,run);
float width = .022+.035*frac(seed.y*35.);
float drag = lengthMask*(1.-smoothstep(.0,width+.06*pixelCm,abs(groove)));
float pores = smoothstep(.60,.91,clay.CoverNoise(metres,.009));
float rough = .55+.45*saturate(scuff+fleck);
dry *= 1.+closeDetail*rough*(.23*worked-.34*drag-.29*pores);
bumps += closeDetail*rough*(float2(.02,.78)*worked+
    across*clamp(groove/width,-1.,1.)*drag*1.2);

// Instantaneous shading only. Soil contact uses the building datum, never
// the bottom of a strip. Wind is the direction of travel, in metres/second.
float height = Position.z-FoundationCm;
float soil = saturate(SoilSaturation);
float contact = 1.0-smoothstep(0,14+soil*32+patch*14+fleck*9,height);
float liquid = smoothstep(-1,2,MeanTemperature);
float rain = liquid * (1.0-exp(-.22*max(PrecipitationMm,0)));
float windward = saturate(-dot(n.xy,Wind.xy)*.18);
float wet = saturate(soil*contact + rain*(.16+.66*windward+.76*saturate(n.z)));
float snow = smoothstep(-25,25,Position.z-SnowLine)*smoothstep(.45,.9,n.z);
float relief = (.47+.37*scuff)*(1.0-smoothstep(3500,10500,distance(Position,CameraPosition)));
Normal = normalize(n + (along*bumps.x+down*bumps.y)*relief*(1.0-snow));
Roughness = lerp(clamp(.51+.40*grit+.06*scuff-.24*wet,.46,.97),.91,snow);
float3 surface = dry * (1.0-.17*contact) * (1.0-.39*wet);
return lerp(surface,float3(.82,.86,.90),snow);
