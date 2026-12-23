// Stay in the original unit envelope as the carrier turns and stoops.
// Fade fine marks before a pixel covers a stitch or several fibres.
float3 p = Rest.xyz;
float footprint = max(length(ddx(p)),length(ddy(p)));
float fine = 1.-smoothstep(.3,1.6,footprint);
float detail = 1.-smoothstep(1.5,5.,footprint);
float3 tint = Dye.rgb;
float grain = 0.;
if (fine>0.) {
    float3 h = frac(floor(p*1.22)*float3(.1031,.1030,.0973));
    h += dot(h,h.yzx+33.33);
    grain = frac((h.x+h.y)*h.z)-.5;
}
float fold = sin(p.z*.24 + sin(.16*p.x)+.8*sin(.19*p.y));
float wear = smoothstep(.5,1.,fold)*smoothstep(6.,32.,abs(p.z));
float tone = .96+.045*fold+(Litres>0. ? .043 : .17)*grain*fine+.06*wear;
if (detail>0.) {
    // Raised welts at the side joins, with short alternating stitches.
    float seamDistance = abs(p.x-.38*sin(.26*p.z));
    float welt = 1.-smoothstep(.1,.9,seamDistance);
    float crease = 1.-smoothstep(.15,.78,abs(seamDistance-1.12));
    float stitch = smoothstep(-.15,.42,cos(p.z*2.32))*welt;
    float flank = smoothstep(20.,38.,abs(p.y));
    tone += flank*detail*(.18*welt-.29*crease+.56*stitch*fine);
    tone += fine*.054*sin(3.4*p.z+.47*fold)*sin(p.x*3.51+p.y*3.4);
}
// Bound leather drawn into a neck. A seam around the perimeter
// joins two panels. Keep folds and scuffs fixed as the carrier turns.
float relief = 0.;
Roughness = .9;
if (Litres>0.) {
    float a = atan2(p.y,p.x+.0001);
    float throat = smoothstep(33.,36.,p.z);
    float tight = smoothstep(3.,18.,Litres);
    float stretch = smoothstep(8.,34.,p.z);
    float pleats = cos(6.*a+.036*p.z+sin(.16*p.z)*.25);
    float crimp = pow(saturate(.5+.5*pleats),4.)*stretch*(1.-throat);
    float3 pos = p*.31;
    float coarse = ValueNoise3D_ALU(pos*.38,false,1.);
    float follicle = 0.;
    if (fine>0.) follicle = ValueNoise3D_ALU(pos*4.75,false,1.);
    float seamGap = abs(p.y+.45*sin(.24*p.z)+.13*coarse);
    float join = (1.-smoothstep(.42,1.51,seamGap))*(1.-throat);
    float inset = (1.-smoothstep(.21,.83,abs(seamGap-1.81)))*(1.-throat);
    float travel = atan2(p.z+7.,p.x+.001);
    float thread = smoothstep(-.34,.38,cos(94.*travel+.44*p.y))*(1.-smoothstep(1.2,3.1,fwidth(94.*travel)));
    float cord = smoothstep(35.,38.,p.z)*(1.-smoothstep(42.,44.,p.z));
    float twine = sin(p.z*1.91+1.44*sin(2.*a)+22.*a);
    float scuff = smoothstep(.24,.68,coarse+.47*follicle);
    float lower = 1.-smoothstep(-45.,-15.,p.z+3.*coarse);
    float pull = sin(.68*p.z+.13*p.x+1.8*coarse)*smoothstep(13.,30.,abs(p.y));
    tone *= 1.+detail*(.14*coarse+.064*follicle+.19*scuff+.066*pull
                       -.37*crimp-.31*inset-.13*join+cord*.22*twine-.29*lower);
    tint = lerp(tint,float3(.54,.326,.157),detail*join*thread*.73);
    relief = detail*(.13*join-.081*inset+.066*thread*join-.117*crimp
                     +.011*follicle+.034*coarse+.067*cord*twine
                     +.083*pull*(1.-.6*tight));
    Roughness = saturate(.62+.072*coarse+.11*cord+.09*scuff-.087*lower);
}
// Dried reeds and their ties share the load material. The section
// tag is constant across each shell. Keep fibres in the bundle's
// rest frame and fade the grooves before they become subpixel.
if (RegionUV.x>1.5) {
    float a = atan2(p.y,p.x+.0001);
    float tie = step(3.5,RegionUV.x)*(1.-step(5.5,RegionUV.x));
    float tips = step(5.5,RegionUV.x);
    float3 plane = cross(ddx(p),ddy(p));
    float cap = smoothstep(.75,.98,abs(plane.z)/max(length(plane),.00001));
    float bend = .33*sin(.071*p.z+3.*a)+.12*sin(.14*p.z+11.*a);
    float stem = 94.*a+bend;
    float visibility = 1.-smoothstep(1.5,3.15,fwidth(stem));
    float ridge = cos(stem);
    float hollow = smoothstep(.46,.99,-ridge);
    float groups = .12*sin(17.*a)+.057*cos(37.*a+.017*p.z);
    float fibre = .09*sin(3.*stem+.3*sin(p.z*.13))*(1.-smoothstep(.49,1.06,fwidth(stem)));
    float wrap = 3.25*p.z+.22*sin(a*4.);
    float twist = 73.*a+wrap;
    float rope = .14*cos(wrap)+.086*sin(twist);
    float crush = exp(-.17*pow(abs(p.z-18.),2.))+exp(-.17*pow(abs(p.z+22.),2.));
    float blade = visibility*(.097*ridge-.31*hollow)+fibre;
    float body = (1.-tips)*(1.-cap);
    float strand = body*(groups+blade-.37*crush);
    tone = .96+.097*grain*fine+detail*lerp(strand-.30*cap*(1.-tips),rope*visibility,tie);
    relief = detail*visibility*lerp(body*(.052*ridge-.061*hollow),.055*cos(wrap)+.025*sin(twist),tie);
    Roughness = .84+.064*grain;
}
float3 n = normalize(Up.xyz);
float3 dx = ddx(World.xyz), dy = ddy(World.xyz);
float3 r1 = cross(dy,n), r2 = cross(n,dx);
float det = dot(dx,r1);
float3 gradient = ddx(relief)*r1+ddy(relief)*r2;
Normal = normalize(n-sign(det)*gradient/max(abs(det),.00001));
return tint*tone;
