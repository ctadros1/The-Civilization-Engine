// The ISM supplies a rigid hand transform. Rotate the local vertex
// normal by the same joint angles as the pad before interpolation.
BentNormal = RestNormal.xyz;
// Shade the intersecting roots as one convex pad. Drive both sides
// by the same palmar envelope, fading back to each finger before
// its first moving ring. Leave thumb, tips and wrist independent.
if (Rest.z>0. && Rest.z<4.2 && (RegionUV.x<1. || RegionUV.x>=2.)) {
    float bridge = smoothstep(.6,2.,Rest.z)*(1.-smoothstep(2.85,4.2,Rest.z));
    float3 shell = float3(Rest.x/2.56,Rest.y/17.64,.13+.12*(Rest.z-2.));
    BentNormal = normalize(lerp(BentNormal,normalize(shell),.87*bridge));
}
// Only the heel behind the last tested palm station can move.
// Shear over 2.2 cm. Transform normals by the inverse transpose,
// easing the slope at the ring shared with the fixed palm.
if (RegionUV.x<1. && Rest.z< -4.59) {
    float2 draw = float2(WristX,WristY);
    float blend = saturate((-Rest.z-4.6)/2.2);
    float slope = lerp(.43,1.,blend)/2.2;
    BentNormal.z += dot(RestNormal.xy,draw)*slope;
    BentNormal = normalize(BentNormal);
    return float3(draw*blend,0.);
}
// Local centimetres. Only a meal reach opposes the thumb. Preserve
// the original thumb and palm contact planes for tool and roof grips.
if (RegionUV.x>=1. && RegionUV.x<2. && Opposition>0.) {
    float side = sign(Rest.y);
    float weight = smoothstep(-3.6,.9,Rest.z)*Opposition;
    float2 joint = float2(.2,3.5);
    float2 ray = float2(Rest.x,abs(Rest.y))-joint;
    float s,c;
    sincos(1.12*weight,s,c);
    BentNormal.xy = float2(c*RestNormal.x+side*s*RestNormal.y,
                           c*RestNormal.y-side*s*RestNormal.x);
    float2 turn = joint+float2(c*ray.x+s*ray.y,c*ray.y-s*ray.x);
    return float3(turn.x-Rest.x+.86*weight,side*(turn.y-.89*weight)-Rest.y,.44*weight);
}
// Flex the fingers around two joints, curling the outer fingers further.
// During a meal let the ring and little fingers fold into the palm.
// Keep the middle pad on its measured lip target. Tool and roof
// grips use exactly the original two angles.
float digit = floor(RegionUV.x);
float follow = digit>4.5 ? .30 : digit>3.5 ? .16 : 0.;
// The four deltas are zero outside an actual two-handed sheaf grip.
// Never move the thumb or wrist with a neighbouring digit.
float extra = digit<1.5 ? 0. : digit<2.5 ? IndexCurl : digit<3.5 ? MiddleCurl :
              digit<4.5 ? RingCurl : LittleCurl;
float strength = saturate(Grip+Opposition*follow+extra);
float2 p = Rest.xz;
float spread = saturate(abs(Rest.y) / 4.0);
float2 joint = float2(0.1, 4.2);
float a = strength * (0.44 + 0.18 * spread) * smoothstep(4.2, 5.8, p.y);
float b = strength * (0.60 + 0.24 * spread) * smoothstep(7.0, 8.6, p.y);
float2 mid = float2(0.5, 7.0);
float s, c;
sincos(b, s, c);
float2 d = p - mid;
p = mid + float2(c*d.x + s*d.y, c*d.y - s*d.x);
sincos(a, s, c);
d = p - joint;
p = joint + float2(c*d.x + s*d.y, c*d.y - s*d.x);
sincos(a+b,s,c);
BentNormal.xz = float2(c*BentNormal.x+s*BentNormal.z,c*BentNormal.z-s*BentNormal.x);
return float3(p.x - Rest.x, 0.0, p.y - Rest.z);
