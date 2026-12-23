// Inputs in head-local centimetres. Only the original portrait occupies
// this V band. Keep every change inside the original head clearance.
// Vary the arc from cheekbone to jaw independently of the chin.
// Fade the shape before the eye, ear, hand contact and nape.
struct LowerFace {
    float3 form(float3 p, float fullness, float age, float width, float reach, float lengthKey) {
        float u = abs(p.y);
        float front = smoothstep(1.,6.,p.x);
        float cheek = exp(-.24*(u-4.52)*(u-4.52)-.19*(p.z+4.1)*(p.z+4.1));
        cheek *= smoothstep(1.,2.9,-p.z)*smoothstep(2.1,3.6,u);
        float angle = smoothstep(4.8,8.6,-p.z)*smoothstep(1.6,4.8,u);
        float chin = smoothstep(7.1,9.7,-p.z);
        float under = smoothstep(6.95,10.8,-p.z);
        float side = smoothstep(2.48,5.68,u)*smoothstep(1.,4.8,p.x);
        float pad = side*smoothstep(1.4,4.7,-p.z)*(1.-smoothstep(6.,9.2,-p.z));
        float3 d = front*float3(cheek*fullness+.93*chin*reach,
            p.y*(.049*cheek*fullness+.194*width*angle),-.22*age*cheek);
        // Round the angle into the chin and carry soft tissue under
        // the arch. Keep the lowest point inside the original envelope.
        d.x += pad*(.25+.30*fullness)-.30*under*front;
        d.y += sign(p.y)*(pad*(.09+.42*fullness)-side*angle*(.28-.41*width));
        d.z += front*under*(.10+.83*lengthKey);
        return d;
    }
};
NormalDelta = float3(0.,0.,0.);
if (abs(RegionUV.y-.5)<.75) return float3(0.,0.,0.);
float3 p = Rest.xyz;
float sh = frac(Pigment*11.73+.31);
float profile = frac(Pigment*23.37+.11);
// Apply the same bridge displacement to the skin, tear duct and
// lid ends. Otherwise a narrow nose leaves a gap at the inner corner.
float bridge = .69*sh*smoothstep(7.8,11.,p.x)*(1.-smoothstep(1.2,2.4,abs(p.y)));
if (RegionUV.x>.69 && RegionUV.x<1.) {
    float upper = step(0.,p.z+.2-.14*lidT);
    float travel = lerp(lowerEdge+.43,upperEdge-.46,upper);
    return float3(.08*lidRim*Lid-bridge,0.,travel*lidRim);
}
float jaw = smoothstep(2.,9.,-p.z);
float3 offset = float3(-.57*profile*jaw,-.16*sh*jaw*p.y,.0);
// Hinge the lower face. Taper across the lip seam into the cheeks,
// keeping the upper lip, nose, ears and back of the neck stationary.
float seam = p.z+6.12-.09*exp(-6.57*p.y*p.y)-.0227*p.y*p.y;
float aperture = lerp(1.-smoothstep(-.23,.06,seam),smoothstep(5.4,8.6,-p.z),
                      smoothstep(.6,2.7,abs(p.y)));
float hinge = OpenJaw*aperture*smoothstep(.9,9.5,p.x);
offset.z -= .59*hinge;
offset.x -= .22*hinge;
offset.x -= bridge;
// The brow follows vertical attention. Taper to zero above the moving
// lid and below the hairline, keeping the duct and both canthi fixed.
if (RegionUV.x<.69 && p.x>3. && p.z>.72 && p.z<3.7) {
    float across = abs(p.y)-3.07;
    float ridge = exp(-.23*across*across)*smoothstep(3.,7.,p.x);
    ridge *= smoothstep(.72,1.4,p.z)*(1.-smoothstep(1.89,3.7,p.z));
    float inner = 1.-smoothstep(1.55,4.47,abs(p.y));
    float tilt = frac(FaceKey*31.7+.42)-.5;
    float focus = saturate(-GazeZ*3.8)*(1.-Lid);
    float height = .22*(FaceKey-.5)+.21*tilt*across+.10*sign(p.y)*tilt;
    height += GazeZ*.43-.08*inner*focus-.045*Lid;
    offset.z += ridge*height;
    offset.x += ridge*(.068*focus+.11*tilt);
    offset.y -= ridge*inner*sign(p.y)*.083*focus;
}
// Sculpt the lower face in rest space. The same location on the upper
// lip must still receive the hand, even as the jaw opens below it.
if (RegionUV.x<.69 && p.x>1. && p.z<-1.) {
    float u = abs(p.y);
    float front = smoothstep(1.,6.,p.x);
    float youth = 1.-smoothstep(.03,.24,AgeFraction);
    float hollow = smoothstep(.31,.78,AgeFraction);
    float cheek = exp(-.24*(u-4.52)*(u-4.52)-.19*(p.z+4.1)*(p.z+4.1));
    cheek *= smoothstep(1.,2.9,-p.z)*smoothstep(2.1,3.6,u);
    float fullness = (FaceKey-.5)*.89+.35*youth-.28*hollow;
    // Shape the tip and alae together. Leave the inner eye, upper
    // lip and the most forward point of the clearance hull intact.
    float nasal = smoothstep(1.,2.64,-p.z)*(1.-smoothstep(4.23,5.34,-p.z))*
                  (1.-smoothstep(1.28,2.87,u))*smoothstep(6.,9.,p.x);
    float tip = exp(-.83*(p.z+3.38)*(p.z+3.38)-.55*u*u);
    float breadth = frac(11.71*FaceKey+.18)-.5;
    float lift = frac(23.63*FaceKey+.77)-.5;
    offset.x -= nasal*tip*.33*frac(13.37*FaceKey+.31);
    offset.y += nasal*p.y*.28*breadth;
    offset.z += nasal*(.48*tip+.11)*lift;
    float width = frac(17.73*FaceKey+.21)-.5;
    float projection = frac(29.17*FaceKey+.34)-.5;
    float lip = exp(-.106*p.y*p.y-1.54*seam*seam);
    LowerFace face;
    float lengthKey = frac(41.33*FaceKey+.15);
    float3 form = face.form(p,fullness,hollow,width,projection,lengthKey);
    offset += form;
    // Transport the smooth rest normal using two deformed tangent
    // directions. Sample the same broad form on both sides of each
    // vertex to avoid a separate, faceted surface per triangle.
    float3 N = normalize(RestNormal.xyz);
    float3 T = normalize(cross(abs(N.z)<.9 ? float3(0,0,1) : float3(1,0,0),N));
    float3 B = cross(N,T);
    float3 dt = face.form(p+.35*T,fullness,hollow,width,projection,lengthKey)
              - face.form(p-.35*T,fullness,hollow,width,projection,lengthKey);
    float3 db = face.form(p+.35*B,fullness,hollow,width,projection,lengthKey)
              - face.form(p-.35*B,fullness,hollow,width,projection,lengthKey);
    float3 bent = cross(.70*T+dt,.70*B+db);
    NormalDelta = normalize(lerp(N,bent*rsqrt(max(dot(bent,bent),.0001)),.87))-N;
    offset.y += front*p.y*.31*lip*(frac(9.34*FaceKey+.12)-.5);
    offset.z += front*.18*lip*clamp(seam,-.4,.4)*width;
    // Draw the corners in as the jaw opens. Move one cheek slightly
    // more on the chewing side but keep the hand contact point fixed.
    float side = sign(p.y)*(FaceKey-.5);
    float purse = lip*smoothstep(.44,1.52,u);
    float draw = front*OpenJaw;
    offset.y -= draw*p.y*(.133*purse+.046*cheek*(1.+side));
    offset.x += draw*(.18*purse-.115*cheek);
    offset.z -= draw*(.12*purse+.18*cheek*(1.-side));
}
if (RegionUV.x > 1.25 && RegionUV.x < 2.) {
    if (RegionUV.x > 1.65) {
        // Retract the tied knot inside the skull for a cropped cut.
        float tie = smoothstep(.39,.54,profile);
        float3 anchor = float3(-3.,0.,0.);
        float3 knot = float3(-10.22,0.,-2.81);
        float3 tied = knot+(p-knot)*(.72+.28*sh);
        tied.z += 3.2*sh;
        return lerp(anchor+.15*(p-knot),tied,tie)-p;
    }
    // Keep a continuous part from the hairline to the whorl. Compression
    // takes volume off the exported crown, preserving the clearance bound.
    float crop = smoothstep(.27,.92,sh);
    float partY = p.y+2.6*sin(53.*Pigment)+.12*p.x;
    float groove = 1.-smoothstep(.08,1.54,abs(partY));
    float swept = smoothstep(-4.,4.,partY*sign(sin(53.*Pigment)));
    if (p.x<7. || p.z>3.) {
        float edge = 1.-smoothstep(6.,12.,p.z);
        float split = groove*(1.-crop);
        offset.z = edge*(1.72*profile-.58-.34*split)*smoothstep(-6.,7.,p.x);
        // Preserve thickness over the temples as the hairline shifts.
        offset.xy += p.xy*(.014*sh-.008*split+.026*max(0.,offset.z));
    }
    // Leave extra depth over the forehead where the skull curves forward.
    float top = smoothstep(7.,13.,p.z)*(1.-.71*smoothstep(3.,7.5,p.x));
    float volume = lerp(.16+.67*swept+.45*groove,1.65,crop);
    offset.z -= top*volume;
    offset.x += .32*smoothstep(5.,9.,p.x)*smoothstep(5.,7.,p.z)*(1.-smoothstep(8.,11.,p.z));
    // Lift the locks away from the part and carry their tips across
    // the crown. Use one field for the cap, buried ends and loose hair.
    // Shorter hair stands up at the front instead of lying to the side.
    float comb = sin(53.*Pigment);
    float sideRoll = smoothstep(.05,3.45,-partY*sign(comb));
    float frontRoll = smoothstep(-3.,6.,p.x);
    float above = smoothstep(6.85,11.4,p.z);
    float lift = above*frontRoll;
    float bulk = (.72+.28*abs(comb))*(1.-crop);
    float wave = cos(.97*p.x+.51*abs(partY)+Pigment*53.);
    float waveLift = (.58+.14*wave)*sideRoll+.08;
    offset.z += lift*lerp(.13+.36*profile+.12*wave,waveLift,bulk);
    offset.y -= lift*comb*bulk*(.16+.49*sideRoll);
    // LooseHair encodes a pinned bend in a separate V band. Reuse
    // all scalp offsets, including the profile-dependent parting.
    float bend = saturate((abs(RegionUV.y-.5)-1.32)*5.);
    offset += float3(HairWindX,HairWindY,HairWindZ)*bend;
    // Compress toward the skull only above the temples. Keep locks
    // and their roots on the same continuous displacement field.
    offset.xy -= (p.xy+float2(.64,0.))*crop*.028*smoothstep(1.5,8.5,p.z)*(1.-smoothstep(1.,5.5,p.x));
    // Roll the front of a close cut back toward the forehead. A raised
    // hairline exposes more of the underlying slope. Move the crown,
    // locks and wisps together, tapering out below the pole.
    float roll = smoothstep(5.7,7.8,p.z)*(1.-smoothstep(8.7,11.3,p.z));
    offset.xy -= (p.xy+float2(.64,0.))*(.030+.025*profile)*crop*roll*smoothstep(5.,8.,p.x);
}
return offset;
