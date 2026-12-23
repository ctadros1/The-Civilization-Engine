// The sleeve's local -Z points to the elbow. Pull the cap toward
// the torso with the pose-derived offset. Keep the rolled cuff rigid.
// Share channels 1..3 with the tunic (two thigh angles and left reach).
if (RegionUV.x > 1.5) {
    float3 draw = float3(LeftLeg,RightLeg,LeftReach);
    float cap = smoothstep(-14.,3.5,Rest.z);
    return draw*cap;
}
// In shirt space the upper arm controls the pull on its own armhole.
// Stay clear of the collar, sternum and waist. The larger displacement
// is over the sleeve, with less freedom under the arm.
if (Rest.z > 24.) {
    float2 drag = Rest.y > 0. ? float2(RightReach,RightLift) : float2(LeftReach,LeftLift);
    float outer = smoothstep(8.,21.,abs(Rest.y));
    float cap = smoothstep(24.,45.,Rest.z)*(1.-smoothstep(49.,54.,Rest.z));
    float tension = outer*cap;
    // Compressed cloth bunches on the inside of a reach. Let a softer
    // diagonal crease travel from the armhole towards the sternum.
    float pinch = saturate(sign(Rest.x)*drag.x*.55 + drag.y*.28);
    float fold = sin(.97*Rest.z+.49*abs(Rest.y)-.72*drag.y);
    float gather = .46*pinch*fold*smoothstep(0.,8.,abs(Rest.x));
    return tension*float3(drag.x+sign(Rest.x)*gather,0.,drag.y);
}
// WorkTunic is hip-centred in cm. Each side of the hem rides over its
// own thigh, blending across the front and back. Leave the belt fixed.
float weight = 1.0 - smoothstep(-10.5, 10.5, Rest.z);
float side = smoothstep(-10.0, 10.0, Rest.y);
float bend = lerp(LeftLeg, RightLeg, side);
float contact = smoothstep(-13.0, 11.0, Rest.x * sign(bend));
float angle = clamp(bend * 0.88, -1.12, 1.12) * weight * lerp(0.30, 1.0, contact);
float s, c;
sincos(angle, s, c);
float ease = weight * saturate(abs(bend) * 2.0);
float2 rim = Rest.xz * float2(1.0 + 0.10 * ease, 1.0);
float2 turned = float2(c * rim.x - s * rim.y, s * rim.x + c * rim.y);
// Let the raised edge slide down along the moving thigh. This
// keeps the radial clearance while softening the lift on a stride.
// Fade back to the seated pose as the leg approaches horizontal.
float drop = .56 * max(turned.y - Rest.z, 0.) * (1. - smoothstep(.68, 1.16, abs(bend)));
sincos(bend, s, c);
turned += drop * float2(s, -c);
return float3(turned.x - Rest.x, Rest.y * 0.10 * ease, turned.y - Rest.z);
