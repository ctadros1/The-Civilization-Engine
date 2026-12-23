// Rest coordinates are centimetres, before the same two joint bends
// used for roof and meal contact. U islands distinguish the five digits.
float3 p = Rest.xyz;
float u = abs(p.y);
float width = max(length(ddx(p)),length(ddy(p)));
float detail = 1.-smoothstep(.09,.45,width);
float3 c = Albedo.rgb*skinScale;
Scatter = .23*detail;
float pores = 0.;
if (detail>0.) pores = ValueNoise3D_ALU(7.38*p,false,1.);
c *= float3(1.,.96,.93);
float relief = pores*.0027;
Roughness = .59;
float digit = floor(RegionUV.x);
if (digit>.5) {
    float thumb = 1.-step(1.5,digit);
    float tip = digit<1.5?2.4:digit<2.5?10.4:digit<3.5?11.2:digit<4.5?10.6:8.8;
    float toTip = tip-p.z;
    float center = abs(2.*digit-7.)*lerp(1.,1.08,smoothstep(4.8,tip,p.z));
    center = lerp(center,5.8-.28*toTip,thumb);
    float lateral = u-center;
    float small = step(4.5,digit);
    float along = (toTip-.91)/(.77-.16*small);
    float across = lateral/(.575+.09*thumb-.11*small);
    float dorsal = 1.-smoothstep(.47,.9,p.x);
    float q = pow(abs(along),3.)+pow(abs(across),2.6);
    float plate = (1.-smoothstep(.8,1.22,q))*dorsal;
    float edge = smoothstep(.77,1.33,q)*(1.-smoothstep(1.37,2.65,q))*dorsal;
    float web = smoothstep(2.7,3.87,p.z)*(1.-smoothstep(3.9,5.6,p.z))*smoothstep(.25,.93,abs(lateral))*(1.-thumb);
    // Rims wrap across the knuckle rather than encircling the digit.
    float curved = p.z+.24*lateral*lateral+.039*pores;
    float distal = min(7.8,tip-2.5);
    float joints = min(abs(curved-distal),abs(curved-4.9));
    float crease = min(joints,abs(joints-.24)+.046);
    float fold = (1.-smoothstep(.027,.158,crease))*(1.-thumb);
    fold *= (1.-smoothstep(.4,.93,abs(lateral)))*(.68+.32*dorsal);
    float ridge = exp(-4.*joints*joints)*dorsal*(1.-thumb);
    float pink = saturate(.43*(1.-smoothstep(0.,1.94,toTip))+.29*exp(-joints*joints));
    c *= lerp(float3(1.,1.,1.),float3(1.08,.68,.61),pink);
    c *= 1.-detail*(.19*fold+.19*edge+.26*web);
    float3 nail = lerp(float3(.56,.31,.226),float3(.69,.51,.37),1.-smoothstep(.16,.34,toTip));
    c = lerp(c,nail,plate*detail);
    float moon = smoothstep(.46,.91,along)*plate;
    c *= 1.+.13*moon-.06*ridge;
    relief += .035*plate-.014*edge-.017*fold+.031*ridge;
    Roughness -= .23*plate*detail;
    Scatter *= 1.-plate;
} else {
    float back = 1.-smoothstep(-1.3,.32,p.x);
    float spread = p.y/(.84+.14*smoothstep(-5.,2.,p.z));
    float ridge = pow(abs(sin(1.57*spread)),4.)*back*smoothstep(-6.5,-.4,p.z);
    float wrist = exp(-9.*pow(abs(p.z+4.58+.06*u*u),2.))*(1.-back);
    relief += .068*ridge-.022*wrist;
    c *= 1.+detail*(.045*ridge-.17*wrist);
}
// Continue the same dorsal knuckle peaks onto the finger roots.
float metacarpal = exp(-.6*pow(abs(p.z-2.69+.042*u*u),2.));
metacarpal *= (1.-smoothstep(-1.,.2,p.x))*pow(abs(sin(1.57*p.y)),2.);
c *= lerp(float3(1.,1.,1.),float3(1.06,.81,.73),metacarpal);
relief += .084*metacarpal;
float3 n = normalize(Up.xyz);
float3 dx = ddx(World.xyz), dy = ddy(World.xyz);
float3 r1 = cross(dy,n), r2 = cross(n,dx);
float det = dot(dx,r1);
float3 gradient = ddx(relief)*r1+ddy(relief)*r2;
Normal = normalize(n-detail*sign(det)*gradient/max(abs(det),.00001));
return c*(1.+.038*pores*detail);
