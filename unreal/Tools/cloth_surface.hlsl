// Geometry is in cm, before the thigh offsets. The shoulder and torso
// meshes share one material. Use continuous local coordinates across the
// planar UV islands so a turning resident carries the folds with them.
float3 p = Rest.xyz;
float pixel = max(length(ddx(p)),length(ddy(p)));
float nearFade = 1.-smoothstep(1.1,3.6,pixel);
float fine = 1.-smoothstep(.10,.39,pixel);
float radius = length(p.xy);
float angle = atan2(p.y,p.x+.0001);
float sleeve = step(1.5,RegionUV.x);
float body = 1.-sleeve;
float z = p.z;
float roll = sin(3.*angle+.125*z+6.283185*Tint);
float waist = body * (1.-smoothstep(1.,14.,abs(z-13.)));
float stitches = 1.-smoothstep(.35,.68,Shade.r);
// Suppress angular detail at the shoulder cap and the inside of a
// bent sleeve. Folds gather at the belt and disperse across the back.
float cylinder = smoothstep(3.5,7.3,radius);
float gather = waist + (1.-waist)*(.5+.5*cos(5.*angle-.17*z+roll));
float gathering = (1.-stitches)*cylinder*(.21+.56*gather);
float phase = 14.*angle + 1.53*roll + .58*sin(.47*z+4.*angle) + 5.*Tint;
float folds = .64*sin(phase) + .36*cos(11.*angle-.16*z+roll);
float crease = smoothstep(.21,.94,-folds);
float slant = sin(z*1.31+4.*angle+roll);
float drape = sin(z*.73+3.*angle+.9*roll+1.4*folds);
float pressure = (1.-stitches)*cylinder*(waist*slant+.57*drape);
// Attenuate individual yarns before either period falls below two pixels.
// Soften the coarse checker pattern at face distance. Let a little
// irregular yarn spacing and dye variation survive between the folds.
float slub = sin(17.*angle+.24*z+roll)*cos(1.23*z+7.*angle);
float2 thread = float2(256.*angle+roll+.62*slub,z*15.4+.67*folds+.41*slub);
fine *= cylinder * (1.-smoothstep(1.2,3.,max(fwidth(thread.x),fwidth(thread.y))));
float weave = sin(thread.x)*sin(thread.y);
float pile = .50*sin(59.*angle+.19*z) + .50*cos(6.19*z+.23*roll);
// Narrow folded edge and recessed running stitches around bands.
float band = min(abs(z-11.75),abs(z-14.75));
if (z<0.) band = abs(z+20.55);
if (z>47.) band = abs(z-53.55);
float binding = stitches*(1.-smoothstep(.08,.38,band));
float dash = binding*smoothstep(-.6,.1,sin(angle*69.))*(1.-smoothstep(.09,.22,band));
// The yoke crosses both shoulders from the collar. A seam follows
// the outside of the inset sleeve. Gather fabric diagonally into it.
// Use the mesh region, since a collar can have the radius of a sleeve.
float arm = abs(p.y);
float joinOffset = arm-17.4-.26*(z-45.)+.013*(z-45.)*(z-45.);
float shoulder = body*smoothstep(33.,44.,z)*(1.-smoothstep(51.,53.,z));
float cap = sleeve*smoothstep(-14.,-4.,z)*(1.-smoothstep(1.,5.,z));
float welt = shoulder*exp(-3.8*joinOffset*joinOffset);
float seam = shoulder*exp(-14.*joinOffset*joinOffset);
float tuck = z-42.3+.59*(arm-17.)+.39*roll;
float ridge = cos(2.34*tuck+.74*sin(.9*tuck))*exp(-.051*tuck*tuck);
float tension = shoulder*smoothstep(6.,15.,arm)*ridge + cap*sin(1.78*z+3.*angle+roll);
float sewing = z*7.1+.12*slub;
float hemThread = lerp(.5,smoothstep(-.31,.28,sin(sewing)),1.-smoothstep(.9,2.95,fwidth(sewing)));
float relief = nearFade*(-.075*binding+.068*dash)+nearFade*(gathering*.45*folds+.23*pressure)
             + fine*(.018*weave+.026*pile);
relief += nearFade*(.107*tension+.087*welt-.127*seam+.031*seam*hemThread);
float3 dx = ddx(World.xyz), dy = ddy(World.xyz);
float3 n = normalize(Up.xyz);
float3 r1 = cross(dy,n), r2 = cross(n,dx);
float det = dot(dx,r1);
float3 gradient = ddx(relief)*r1 + ddy(relief)*r2;
Normal = normalize(n - sign(det)*gradient/max(abs(det),.00001));
Roughness = saturate(.88-.16*stitches + fine*.05*pile);
float fibre = 1.+nearFade*(gathering*(.16*folds-.29*crease)+.10*pressure)
                + nearFade*(.046*slub-.20*binding+.44*dash)+fine*(.062*weave+.092*pile);
fibre += nearFade*(.095*tension-.12*welt-.21*seam+.29*seam*hemThread);
return Albedo.rgb * max(.24,fibre);
