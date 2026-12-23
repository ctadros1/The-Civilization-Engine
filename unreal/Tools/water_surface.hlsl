// Shading detail only: geometry, coverage and depth stay with the kernel-fed mesh.
// Position is centimetres; Wind.xy is the reported horizontal wind in metres/second.
float2 p = Position.xy * .01;
float speed = length(Wind.xy);
float2 direction = speed > .001 ? Wind.xy / speed : float2(1, 0);
float2 across = float2(-direction.y, direction.x);
// Break up long specular bands with short, overlapping wave trains. Bend each
// crest across the wind. Integer cycle counts keep the material's 256 s wrap
// continuous. All slopes vanish in still air unless there is a current.
float2 q = float2(dot(p, direction), dot(p, across));
float clockPhase = Seconds * (6.28318530718 / 256.);
float4 spread = float4(-.31, .19, -.07, .51);
float4 k = float4(3.17, 4.73, 7.09, 11.63);
float4 bend = (q.y - spread*q.x) * float4(.68, .93, 1.38, 1.77)
    - clockPhase * float4(11., -17., 23., -29.);
float4 crest = (q.x + spread*q.y)*k + 1.45*sin(bend)
    - clockPhase * float4(89., 109., 133., 171.);
float4 localSpread = spread + (1.45*cos(bend) * float4(.68, .93, 1.38, 1.77)) / k;
float4 waves = cos(crest) * saturate(1. - fwidth(crest)*.30)
    * float4(.44, .39, .31, .21);
float2 slope = min(speed * .006, .085)
    * (direction * dot(waves, float4(1.,1.,1.,1.)) + across * dot(waves, localSpread));
// UV1 carries the kernel's current in metres/second, along the downstream
// centreline. Advect surface detail only: this is not transport or another solver.
// Staggered four-second resets fade out each sample before its coordinates jump.
float currentSpeed = length(Current);
float2 flowingSlope = float2(0, 0);
float phase = frac(Seconds * .25);
[unroll] for (int sampleIndex = 0; sampleIndex < 2; ++sampleIndex) {
    float age = frac(phase + sampleIndex * .5);
    float weight = 1.0 - abs(2.0 * age - 1.0);
    float2 advected = p - Current * (4.0 * age);
    float rippleA = dot(advected, float2(2.2, 1.7)) + 1.17*sin(dot(advected, float2(-.8, 1.3)));
    float rippleB = dot(advected, float2(-1.3, 3.1)) + 1.34*sin(dot(advected, float2(1.6, .84)));
    float detailA = cos(rippleA) * saturate(1.0 - fwidth(rippleA) * .3);
    float detailB = cos(rippleB) * saturate(1.0 - fwidth(rippleB) * .3);
    flowingSlope += weight * (normalize(float2(2.2, 1.7)) * detailA
        + normalize(float2(-1.3, 3.1)) * detailB * .45);
}
// A small presentation normal, not inferred foam, erosion or sediment.
float flowStrength = saturate(currentSpeed) * saturate(CurrentDetail);
slope += flowingSlope * (.02 * flowStrength);
Roughness = .08 + .12 * saturate(speed / 15) + .025 * flowStrength;
return normalize(float3(-slope, 1));
