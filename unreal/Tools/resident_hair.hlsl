// Mesh-space centimetres. Upper and lower limbs also use this material.
// Their original U lies in [0,1]. The face uses the centre of that range
// and a distinct V band to keep the close skin treatment off the limbs.
float3 p = Rest.xyz;
float3 n = normalize(Up.xyz);
float px = max(length(ddx(p)),length(ddy(p)));
float closeUp = 1.-smoothstep(.15,.65,px);
float u = abs(p.y);
float seed = Pigment*53.;
float3 c = Tint.rgb;
if (RegionUV.x<1.25) c *= skinScale;
float relief = 0.;
Roughness = .62;
// Opaque profile opacity. Leave the cornea, scalp and distant instances
// on standard lighting. Filter by projected centimetres per pixel.
Scatter = 0.;
float eyeY = u-3.2;
float eyeZ = p.z+.2-.094*eyeY;
// GazeY includes the inward displacement for this eye. Retain a
// margin at the tear duct even during a steep sideways glance.
float2 irisPlane = float2(eyeY-lidAcross,eyeZ-GazeZ);

float variation = sin(3.1*p.y+sin(4.6*p.z)+seed)*sin(4.3*p.z+1.7*p.x);
// Continue the fine hairs onto the forehead. Measure depth from the
// same swept temple curve as the exported crown in build_residents.py.
float3 rootColour = lerp(float3(.019,.009,.005),float3(.21,.094,.035),Pigment*Pigment);
float fringe = 0.;
float filament = 0.;
if (RegionUV.x<.69 && p.x>1. && p.z>.3 && abs(RegionUV.y-.5)>.75) {
    // FBX mirrors local Y. Reconstruct the original crown azimuth
    // before evaluating its asymmetric temple and widow's peak.
    float theta = atan2(-p.y*1.257,p.x+.64);
    float arc = cos(theta);
    float hairline = -2.8+9.*pow(saturate(arc),.69)+3.94*exp(-18.11*arc*arc);
    hairline += .26*sin(5.*theta)+.12*sin(9.*theta+.61)-.33*exp(-25.*sin(theta)*sin(theta));
    hairline -= .77*exp(-30.86*(arc-.36)*(arc-.36));
    float split = 1.-smoothstep(.08,1.54,abs(p.y+2.6*sin(seed)+.12*p.x));
    float crop = smoothstep(.27,.92,frac(Pigment*11.73+.31));
    float rise = 1.72*frac(Pigment*23.37+.11)-.58-.34*split*(1.-crop);
    float depth = p.z-hairline;
    depth -= rise*smoothstep(-6.,7.,p.x);
    float sweepDir = tanh(2.*theta+.28*sin(seed));
    float drift = ValueNoise3D_ALU(float3(theta*18.+seed,depth*.95,seed),false,1.);
    float rake = 201.*theta-(3.+9.*sweepDir)*depth+seed+2.1*sin(31.*theta+1.9*depth+seed)+4.6*drift;
    float fibres = 2.72*rake+1.7*sin(.64*rake+1.85*depth);
    filament = sin(rake)*(1.-smoothstep(.85,3.,fwidth(rake)));
    filament += .73*cos(fibres)*(1.-smoothstep(.85,3.,fwidth(fibres)));
    float bundle = sin(27.*theta-2.5*depth*sweepDir+seed);
    float taper = depth+.079*filament+.108*bundle+.14*drift+.094*variation;
    // Sparse tips give way to an opaque root before the geometry
    // rises out of the forehead. Keep the band off the outer brow.
    // Let wisps extend down the temple in front of the ear. Keep
    // the lower bound above the brow everywhere else.
    float temple = smoothstep(5.41,6.94,u)*smoothstep(1.4,3.6,p.x);
    float roots = smoothstep(-.91,.38,taper+.29*temple);
    float tips = smoothstep(-1.52,-.19,taper+.47*temple);
    float down = tips*(.14+.38*saturate(filament+.23*bundle));
    fringe = saturate(roots+down)*smoothstep(1.,2.4,p.x)*smoothstep(1.32,2.35,p.z+temple);
}
if (RegionUV.x < -.5) {
    // Neck X/Y are stretched across the fitted distance. Keep skin
    // grain close to the head's frequency and soften the nape join.
    float3 q = p*float3(.107,.107,.21);
    float fineSkin = sin(23.*q.z+3.*sin(17.*q.y))*sin(27.*q.y+5.*q.x);
    float patch = sin(3.1*q.y+sin(4.6*q.z))*sin(4.3*q.z+1.7*q.x);
    float nearNeck = 1.-smoothstep(1.,3.5,px);
    float underJaw = smoothstep(5.,34.,p.z)*smoothstep(-28.,30.,p.x);
    c *= (1.-.16*underJaw)*(1.+nearNeck*(.048*patch+.038*fineSkin));
    relief = nearNeck*(.0031*fineSkin+.005*patch);
    Roughness = .59+.038*patch;
    Scatter = .23*(1.-smoothstep(.13,.36,max(length(ddx(q)),length(ddy(q)))));
} else if (RegionUV.x >= 2.) {
    // The surface bulge follows gaze. The recessed iris moves less
    // than a millimetre toward the observer at an oblique angle.
    // Use the normal field on the front of the eye to recover the
    // horizontal and vertical tangents without another interpolator.
    float3 across = cross(float3(0.,0.,1.),n);
    across *= rsqrt(max(dot(across,across),.0001));
    float3 upward = cross(n,across);
    float2 slope = float2(dot(EyeView,across)*sign(p.y),dot(EyeView,upward));
    float lens = saturate(1.-dot(irisPlane,irisPlane)*2.22);
    irisPlane -= .092*closeUp*slope*(1.-smoothstep(.48,.85,length(irisPlane)));
    float radius = length(irisPlane);
    float iris = 1.-smoothstep(.515,.605,radius);
    float angle = atan2(irisPlane.y,irisPlane.x+.00001);
    float3 color = lerp(float3(.065,.024,.011),float3(.078,.124,.10),smoothstep(.52,.92,Pigment));
    // Irregular radial fibres and a darker limbus. Filter the fine
    // spokes before they become smaller than a pixel in a wide shot.
    float spoke = 53.*angle+2.6*sin(21.*angle+seed)+9.*radius;
    float strands = sin(spoke)*(1.-smoothstep(.9,3.,fwidth(spoke)));
    float ring = sin(14.*angle+seed+2.8*radius);
    float collarette = exp(-170.*(radius-.32)*(radius-.32));
    color *= 1.94+.39*ring+.49*strands+.81*collarette;
    color *= 1.-.47*smoothstep(.39,.55,radius);
    color = lerp(float3(.009,.005,.004),color,smoothstep(.17,.26,radius)*(1.-smoothstep(.39,.54,radius)));
    float rim = .23*smoothstep(.63,1.3,abs(eyeY));
    // The whites turn into the socket on both sides of the cornea.
    // Warm the conjunctiva progressively as it meets the lower rim.
    float canthus = smoothstep(.45,1.31,abs(eyeY));
    c *= float3(.82,.81-rim,.78-rim)*(1.-.26*canthus);
    c = lerp(c,color,iris)*(.79+.21*(1.-smoothstep(-.26,.48,eyeZ)));
    float t = lidT;
    float upper = upperEdge*lidRim;
    float lower = lowerEdge*lidRim;
    float opening = min(upper-eyeZ,eyeZ-lower);
    // Shade under the upper lid and in the recessed corners. Mask
    // reflections as the rims meet, even at the last fraction of a blink.
    // Narrow the visible white at the corners and deepen the shadow
    // under the lashes at a grazing angle.
    float grazing = 1.-saturate(dot(n,EyeView));
    float shade = smoothstep(.015,.49,upper-eyeZ);
    float lash = 1.-smoothstep(.018,.104+.068*grazing,upper-eyeZ);
    c *= 1.-.57*lash;
    c *= 1.-.49*smoothstep(.49,.90,abs(t));
    c *= (.45+.55*shade)*(1.-.38*t*t);
    float meniscus = (1.-smoothstep(.014,.134,eyeZ-lower))*lidRim;
    c *= lerp(float3(1.,1.,1.),float3(.91,.64,.57),meniscus*(1.-iris));
    float skin = 1.-smoothstep(-.055,.025,opening)*smoothstep(0.,.115,upper-lower);
    // As the opening closes, the upper lid covers the former
    // corneal surface. Put the lash at the moving seam only.
    float covered = smoothstep(.38,.90,Lid);
    float lidTone = smoothstep(.0,.125,abs(eyeZ-upper));
    float3 veil = skinScale*lerp(float3(.426,.212,.128),float3(.46,.233,.151),covered);
    c = lerp(c,veil*lerp(.43+.57*lidTone,.93+.07*lidTone,covered),skin);
    // Continue the orbital shadow over the blink. Let the thin skin
    // fold over the ball and shade the outer corners under the brow.
    float foldDepth = (eyeZ-upper)/max(.1,lidRim);
    float arc = exp(-27.*(foldDepth-.54)*(foldDepth-.54));
    float margin = exp(-185.*foldDepth*foldDepth);
    float crease = skin*covered*lidRim;
    c *= 1.-crease*(.15+.15*arc+.24*margin+.18*t*t);
    relief += .012*crease*(1.-arc-.56*margin);
    Scatter = .16*skin*covered*closeUp;
    // Warm the corners of the sclera and give the upper lid a wet, dark rim.
    float tear = smoothstep(.63,1.,abs(t))*(1.-skin);
    c *= lerp(float3(1.,1.,1.),float3(.78,.47,.43),tear);
    float duct = (1.-smoothstep(-.81,-.54,t))*(1.-skin);
    c = lerp(c,float3(.21,.066,.048),.82*duct);
    c *= 1.-.53*(1.-skin)*(1.-smoothstep(.025,.13,abs(upper-eyeZ)));
    // The lash root crosses the skin at the temple. Keep the line
    // from vanishing into the shadow above the tear film.
    float root = 1.-smoothstep(.012,.082,abs(upper-eyeZ));
    c *= 1.-.42*root*lidRim*(1.-covered);
    // The tear film follows both rims and catches scene lighting.
    float film = (1.-skin)*(1.-smoothstep(.025,.122,opening));
    c *= lerp(float3(1.,1.,1.),float3(.92,.68,.60),film);
    // A smooth bulge in the tear film follows gaze over the eye's
    // forward-facing normal. The scene supplies the reflection.
    // Approximate a broad skylight reflected in the curved tear film.
    // Keep this in the lit colour, with no emission in dark rooms.
    float3 reflected = reflect(-EyeView,n);
    // The top lid cuts off the sky reflection where it covers the
    // cornea. Fade the broad reflection before the point highlight.
    float horizon = smoothstep(.08,.46,reflected.z);
    // A thin, curved strip below the lashes still sees the sky.
    // Ease into shadow before the lid meets the iris.
    float skyMask = smoothstep(.008,.173,upper-eyeZ)*(.68+.32*iris);
    float visible = closeUp*(1.-skin)*smoothstep(.005,.105,opening);
    float glint = exp(-95.*(reflected.z-.43)*(reflected.z-.43)
                      -62.*(slope.x-.12*sign(p.y))*(slope.x-.12*sign(p.y)));
    // The tear film reflects more sky at oblique angles. Keep the
    // diffuse band under the lid while restoring the far eye's glint.
    float skylight = .044+.023*smoothstep(.055,.32,grazing);
    c += visible*float3(.77,.88,1.)*(skylight*horizon*skyMask+.76*glint+.066*film);
    // A narrow wet margin follows the curved lower lid. Let the
    // inner corner remain warmer than the white of the eye.
    float lowerLine = exp(-452.*(eyeZ-lower-.036)*(eyeZ-lower-.036));
    c += visible*float3(.081,.060,.051)*lowerLine*(1.-covered);
    relief += closeUp*(.014*film+.056*lens*lens*(1.-skin));
    Roughness = lerp(lerp(.19,.105,max(iris,film)),.61,skin);
    // Covered cornea belongs to the eyelid. Its normal must follow
    // the cheek toward the temple even while the eye is open.
    // Rotate from the radial normal to the slope of the orbital rim.
    float orbitalSlope = (.68+.82*t)/1.49;
    float radialSlope = .84*eyeY;
    float turn = (orbitalSlope-radialSlope)/(1.+orbitalSlope*radialSlope);
    float3 wrap = n+across*(sign(p.y)*turn);
    wrap -= upward*dot(n,float3(0.,0.,1.))*(.48+.19*covered);
    n = normalize(lerp(n,wrap,skin));
} else if (RegionUV.x > 1.25) {
    // Sweep from the temples up and back toward the nape. Blend into
    // a local part over the crown, where azimuth becomes singular.
    float a = atan2(p.y,p.x+1.1);
    float b = atan2(p.z-2.,length(p.xy)+.001);
    float whorl = .44*sin(3.*a+seed)+.56*sin(6.*a-3.*b+seed);
    float wave = .17+.41*frac(Pigment*13.47);
    float part = p.y+2.6*sin(seed)+.12*p.x;
    float crop = smoothstep(.27,.92,frac(Pigment*11.73+.31));
    float groove = (1.-smoothstep(.07,.58,abs(part)))*smoothstep(6.8,11.,p.z)*(1.-crop);
    float flow = b-.69*cos(a)+wave*(.094*whorl+.031*sin(a*7.+b*11.));
    flow = lerp(flow,1.1-.095*abs(part)-.056*p.x,smoothstep(9.1,13.7,p.z));
    // Track a swept part on longer hair. Short strands turn gradually
    // around the crown and break into irregular clusters at the tips.
    flow = lerp(flow, .61*b-.34*cos(a)+.064*whorl+.018*variation,crop);
    // Replace the polar coordinates before the rings converge. Use
    // rest centimetres for the stubble as well as the long fibres so
    // a short cut never produces radial spokes at the top of the head.
    float poleWeight = smoothstep(10.6,13.25,p.z);
    float sweptY = p.y+.32*sin(.95*p.x+.42*p.y+seed);
    float clipped = .72-.078*sweptY-.041*p.x+.016*variation;
    flow = lerp(flow,clipped,crop*poleWeight);
    a = lerp(a,.24*sweptY,poleWeight);
    b = lerp(b,1.3-.097*p.x,poleWeight);
    whorl = lerp(whorl,sin(.93*sweptY+.64*p.x+seed),poleWeight);
    if (RegionUV.x>1.65) flow = atan2(p.y,p.z+2.83)+.19*sin(1.3*p.x);
    // Irregular bundles split into finer fibres. Filter the three
    // scales independently so distant heads keep their broad tones.
    // Vary spacing along each lock. Keep the strand phase independent
    // of the bundle ripples so adjacent fibres don't merge into bands.
    float breakup = ValueNoise3D_ALU(float3(23.*flow,2.6*a+seed,4.1*b),false,1.);
    float phase = (49.+14.*Pigment)*flow+.58*sin(21.*flow+seed)+.46*breakup;
    // Split the broad ribbons into small groups of strands. Their
    // direction diverges slightly near the forehead and temples.
    float breakupFine = 0.;
    if (closeUp>0.) breakupFine = closeUp*ValueNoise3D_ALU(float3(74.*flow,6.7*a+seed,9.*b),false,1.);
    float layer = 2.95*phase+.76*sin(9.*a+.57*phase)+.65*sin(13.*b-11.*a)+1.3*breakupFine;
    // Fan out from the part. The fine fibres used to inherit every
    // compression of the broad locks and vanished together in side light.
    // Work in rest centimetres to keep spacing over the flatter temples.
    float sweep = smoothstep(.16,3.8,abs(part))*(1.-.7*crop);
    float across = p.z-.35*p.x-(1.-sweep)*.42*abs(part);
    float comb = lerp(9.2*flow,across,.58*smoothstep(1.4,5.6,p.x)
                      *(1.-smoothstep(8.7,12.3,p.z))*(1.-.68*crop));
    float strand = 34.*comb+.89*sin(19.*comb+7.*a)+1.3*breakup+2.1*breakupFine;
    float splitPhase = 48.*comb+4.2*whorl+2.6*breakupFine+.51*p.y+seed;
    float coarse = (1.-smoothstep(1.,3.,fwidth(phase)))*closeUp;
    float mediumWeight = (1.-smoothstep(1.,3.,fwidth(layer)))*coarse;
    float fine = (1.-smoothstep(1.,3.,fwidth(strand)))*closeUp;
    float splitWeight = (1.-smoothstep(.8,2.9,fwidth(splitPhase)))*closeUp;
    float lock = sin(phase+.89*sin(.7*phase))*coarse;
    float wisps = cos(layer)*mediumWeight;
    float fibre = .78*sin(strand)*fine+.66*cos(splitPhase)*splitWeight;
    // Follow long fibres out from the part. Comb a second, coarser
    // layer in scalp centimetres so it survives foreshortening near
    // the temples when the high-frequency fibres have filtered out.
    float band = smoothstep(1.6,6.,p.z)*(1.-smoothstep(10.8,13.6,p.z));
    band *= 1.-smoothstep(1.58,1.65,RegionUV.x);
    float fall = p.z-.39*p.x-.36*sqrt(.1+part*part);
    float ripple = 2.1*sin(1.3*fall+.53*p.x+seed)+1.8*breakupFine;
    float wavelet = 12.*fall+ripple+.32*sin(3.4*p.x+fall);
    float combWeight = closeUp*band*(1.-.82*crop);
    float waveMask = 1.-smoothstep(.9,3.,fwidth(wavelet));
    float subWave = 1.76*wavelet+.8*sin(3.*fall+.92*p.x);
    float stroke = combWeight*(waveMask*sin(wavelet)+.59*cos(subWave)*(1.-smoothstep(.9,3.,fwidth(subWave))));
    // Above the temples use a part-relative coordinate. The azimuth
    // compresses to a point here and loses all the small strokes.
    // Lay fibres from the part down the sides and sweep them back.
    float crestWeight = smoothstep(6.2,10.9,p.z)*closeUp*(1.-.68*crop);
    float spread = sqrt(.042+part*part);
    float combX = p.x+.37*spread+.094*spread*spread+.24*sin(.72*p.x+spread*.8+seed);
    float tuft = 4.1*combX+1.35*sin(1.2*combX+seed)+.55*breakup;
    float thread = 19.*combX+.9*sin(tuft)+1.8*sin(.51*tuft+.58*spread)+seed;
    float fly = 1.63*thread+1.54*sin(4.8*combX+.58*spread);
    float ridges = cos(tuft)*(1.-smoothstep(.75,2.9,fwidth(tuft)));
    float fineHair = sin(thread)*(1.-smoothstep(.85,3.,fwidth(thread)))
                   + .73*cos(fly)*(1.-smoothstep(.85,3.,fwidth(fly)));
    float crown = crestWeight*(.57*ridges+fineHair);
    float sparkle = (.25*fibre+.18*wisps+.09*lock+.12*stroke+.19*crown);
    float g = smoothstep(.08,.91,Grey+sparkle*min(Grey,1.-Grey)*1.4);
    c = lerp(rootColour,float3(.40,.35,.30),g);
    c *= max(.28,.94+.045*lock+.16*wisps+.43*fibre+(.12*crop*variation+.19*breakup+.27*breakupFine)*closeUp);
    c = lerp(c,float3(.27,.122,.071),groove*(.22+.08*wisps));
    // V carries distance from the rolled hairline in both FBX and
    // flipped UVs. Leave the knot and the overlying locks fully opaque.
    float root = RegionUV.x>1.65 ? 1. : saturate((abs(RegionUV.y-.5)-1.)*5.);
    float rake = a*231.+seed-72.*root+2.2*sin(47.*a+12.*root)+1.4*variation;
    float tips = sin(rake)*(1.-smoothstep(1.,3.,fwidth(rake)));
    float edge = smoothstep(.008,.15,root+.071*tips+.037*wisps+.026*lock);
    // Skin-coloured highlights at the root looked like an exposed band.
    c *= lerp(.82+.16*tips,1.,edge)*max(.52,1.+.28*stroke);
    relief = .004*lock+.0038*wisps+.0041*fibre+.004*tips*(1.-edge)-.021*groove+.004*crop*variation*closeUp;
    // Scatter the highlight over the sweeping locks at the brow.
    float crest = smoothstep(3.5,8.5,p.x)*smoothstep(2.,5.,p.z);
    Roughness = .68-.019*lock-.031*wisps-.062*fibre-(.106+.044*breakup)*closeUp;
    c *= max(.44,1.+.32*crown);
    relief += .009*stroke+.013*crown;
    // Short, overlapping clumps follow the swept fringe. The rest-space
    // coordinate stays continuous through the front locks and side hairs.
    // Keep the broader shadows after the fine fibres filter away.
    float rootsFront = closeUp*crop*smoothstep(2.,7.,p.x)*band;
    float fallLine = p.y+.23*p.x+.4*sin(.46*p.z+.31*p.y+seed);
    float tuftLine = 6.1*fallLine+.78*breakup+.8*sin(2.*fallLine+p.z*.56);
    float tipsLine = 28.3*fallLine+1.52*breakupFine+1.4*sin(tuftLine);
    float streaks = cos(tipsLine)*(1.-smoothstep(.72,2.85,fwidth(tipsLine)));
    float clump = rootsFront*(.48*cos(tuftLine)*(1.-smoothstep(.65,2.6,fwidth(tuftLine)))+.67*streaks);
    relief += .013*clump;
    c *= 1.+.39*clump;
    Roughness += .039*rootsFront-.09*clump;
    Roughness += crestWeight*.068-.071*crown+.064*poleWeight;
    Roughness += crest*(.101+.037*breakupFine+.026*wisps)-.041*stroke;
    // Fine strands disappear first in motion. Carry the same bends
    // through broader, irregular groups so dark hair retains depth.
    float bundle = .97*p.x+.51*abs(part)+seed;
    float arc = bundle+.28*sin(.78*spread+seed)+.21*breakup;
    float clumps = .62*cos(3.7*arc)+.38*sin(6.1*arc+.8*variation);
    float strands = 11.3*arc+.8*sin(3.7*arc)+.72*breakupFine;
    float silk = sin(strands)*(1.-smoothstep(.85,2.95,fwidth(strands)));
    float scalp = smoothstep(4.6,9.2,p.z)*(1.-smoothstep(1.58,1.65,RegionUV.x));
    float textureWeight = scalp*closeUp*(1.-.45*crop);
    float groups = textureWeight*(.61*clumps*(1.-smoothstep(.12,.48,fwidth(arc)))+.56*silk);
    c *= max(.42,1.+.41*groups+.08*textureWeight*ridges);
    relief += .027*groups;
    Roughness += textureWeight*.036-.079*groups;
} else if (RegionUV.y > 1.25 || RegionUV.y < -.25) {
    float nose = exp(-.41*u*u-.11*(p.z+2.)*(p.z+2.));
    float cheek = exp(-.19*pow(abs(u-4.4),2.)-.19*pow(abs(p.z+3.1),2.));
    float orbit = exp(-.135*eyeY*eyeY-.36*eyeZ*eyeZ);
    float recess = smoothstep(.63,1.02,u)*exp(-.83*eyeY*eyeY-2.45*eyeZ*eyeZ);
    float brow = exp(-.27*eyeY*eyeY-2.*(eyeZ-1.4)*(eyeZ-1.4));
    float mouth = exp(-.22*u*u-1.9*(p.z+6.16)*(p.z+6.16));
    float front = smoothstep(3.,7.,p.x);
    float flush = (.53*cheek+.51*nose+.21*mouth)*front;
    // Sample irregular pigment and pores in the undeformed skin. Keep
    // them fixed to the head through blinks, chewing and camera motion.
    float3 samplePos = p+float3(seed,seed*.59,seed*.77);
    float micro = 1.-smoothstep(.058,.157,px);
    float vessels = 0.;
    if (closeUp>0.) vessels = ValueNoise3D_ALU(samplePos*1.27,false,1.);
    float pores = 0.;
    if (micro>0.) pores = micro*ValueNoise3D_ALU(samplePos*7.38,false,1.);
    // Pigment clusters span several pores. Fade fine detail before
    // it aliases, while retaining broad variation across each cheek.
    float pigmentPatch = 0.;
    if (closeUp>0.) pigmentPatch = ValueNoise3D_ALU(samplePos*.57,false,1.);
    float freckles = .53+.47*frac(Pigment*17.53+.71);
    // Keep broad colour variation on the cheek. Sharp pigment
    // and relief at the same pore amplify one another in side light.
    float malar = saturate(1.52*cheek)*front;
    float spots = smoothstep(.36,.72,pores+.22*vessels)*front*(.94*cheek+.57*nose+.11)*freckles;
    spots *= 1.-.52*malar;
    float warm = closeUp*vessels*(.36+.53*cheek+.38*nose);
    c *= 1.+warm*float3(.148,-.067,-.089);
    c *= 1.+closeUp*pigmentPatch*float3(.092,.116,.131);
    float ear = smoothstep(7.85,8.74,u)*(1.-smoothstep(1.8,4.6,p.x));
    float diffusion = 1.-smoothstep(.13,.36,px);
    // Keep the diffusion length short on the cheek. A broader filter
    // buries the pore relief, particularly where light strikes sideways.
    float sensitive = saturate(front*max(orbit,1.42*mouth));
    // Let light through the thin outer ear. Preserve the recessed
    // cartilage and shaded canal on the inner side of the rim.
    float shell = ear * smoothstep(8.63,9.51,u);
    Scatter = diffusion*(.207+.28*shell+.043*front*cheek+.13*nose)*(1.-.86*sensitive);
    // Keep occlusion on the underside of each ala as the nose changes shape.
    float ala = u-.875;
    float depth = p.z+4.07-.25*ala;
    float vent = 8.6*ala*ala+36.*depth*depth;
    float nostril = (1.-smoothstep(.42,1.42,vent))*front;
    float fold = exp(-28.*pow(abs(u-1.69+.36*(p.z+4.)),2.)-.84*pow(abs(p.z+4.41),2.))*front;
    c *= 1.-.22*exp(-.52*vent)*front-.14*fold;
    c = lerp(c,float3(.049,.012,.008),.91*nostril);
    float age = smoothstep(.21,.76,AgeFraction);
    float furrow = sin(p.z*7.+.16*p.y*p.y+sin(p.y*.75)+seed);
    float crease = age*smoothstep(2.3,4.,p.z)*(1.-smoothstep(4.,6.2,p.z))*furrow;
    // Break up the flush along the upper cheek, avoiding a red disc.
    float cheekArch = p.z+2.83-.22*(u-4.);
    float bone = exp(-.31*(u-5.12)*(u-5.12)-.67*cheekArch*cheekArch);
    flush *= .84+.19*bone+.16*pigmentPatch;
    c *= 1.+.07*front*bone;
    // Taper facial hair before the mouth, ears and cheekbones.
    float border = -p.z+.52*u+.11*variation;
    float jaw = smoothstep(6.5,8.6,border)*(1.-saturate(1.8*mouth));
    float moustache = exp(-3.4*pow(abs(p.z+4.95+.11*u),2.))*
        smoothstep(.05,.56,u)*(1.-smoothstep(2.,2.86,u));
    float whisker = 0.;
    if (Stubble>0. && micro>0.) {
        // Elongate shafts towards the jaw and keep them off the lip.
        float3 beardPos = samplePos*float3(8.5,9.6,4.4);
        beardPos.x += 3.1*p.z;
        whisker = ValueNoise3D_ALU(beardPos,false,1.);
    }
    float follicle = micro*smoothstep(.13,.53,whisker);
    float beard = Stubble*saturate(jaw+.87*moustache)*smoothstep(.5,5.8,p.x);
    float3 ash = lerp(float3(.055,.029,.019),float3(.30,.26,.23),Grey);
    c = lerp(c,ash,beard*(.35+.49*follicle*closeUp));
    float ao = 1.-front*(.165*orbit+.11*recess+.08*brow+.06*beard+.07*crease);
    c *= ao*(1.+closeUp*(.022*variation-.44*spots+.084*pores));
    Scatter *= 1.-saturate((.87+follicle)*beard);
    c *= lerp(float3(1.,.955,.94),float3(1.14,.70,.63),flush);
    c *= 1.-.14*smoothstep(7.,10.,-p.z);
    // The strip between the moving lips stretches in the vertex shader.
    float seam = p.z+6.12-.09*exp(-6.57*u*u)-.0227*u*u;
    float core = (1.-smoothstep(.046,.16,abs(seam+.065)))*(1.-smoothstep(.52,1.94,u));
    // The resting mouth still occludes light where the lips meet.
    float contact = (1.-smoothstep(.012,.084,abs(seam+.025)))*(1.-smoothstep(1.3,2.23,u));
    c = lerp(c,float3(.027,.005,.004),max(.64*contact,core*OpenJaw)*front);
    // The crease follows the upper lid rather than staying on the
    // brow when looking down. Blend at the outer corner.
    // The crease recedes into the socket above a relaxed lid.
    float foldZ = .38+(.51-hood-.62*drape)*lidRim+lidFollow*.53-.17*Lid-.078*eyeY;
    foldZ += .68*(rollLid+.33*sweepLid)*(1.-Lid);
    float hollow = exp(-.69*eyeY*eyeY-3.2*(eyeZ-.58)*(eyeZ-.58));
    float waterline = exp(-36.*pow(abs(eyeZ+(.49-cup)*lidRim),2.))*recess*front*lidRim;
    // End the crease at the corners. Beyond the inner canthus lidRim
    // is zero and the old fold continued across the bridge of the nose.
    float span = smoothstep(-1.17,-.68,lidT)*(1.-smoothstep(.78,1.32,lidT));
    float upperFold = exp(-62.*pow(abs(eyeZ-foldZ),2.))*orbit*front*span*(1.-.63*Lid);
    // The bony arch shades the upper socket as it turns under the brow.
    float shelter = exp(-.28*eyeY*eyeY-1.14*(eyeZ-.85)*(eyeZ-.85));
    c *= 1.-(.27*hollow+.22*shelter)*front-.28*upperFold;
    c *= 1.+.073*front*span*exp(-.39*eyeY*eyeY-28.*pow(abs(eyeZ-foldZ-.19),2.));
    c *= 1.-.21*waterline-.18*upperFold;
    c *= lerp(float3(1.,1.,1.),float3(1.,.78,.72),waterline);
    relief = closeUp*(-(.0084-.0031*malar)*pores+.0023*variation-.014*crease+.015*follicle*beard-.019*upperFold);
    relief -= closeUp*(.023*nostril+.014*fold);
    // A soft lower socket and fine outer folds deepen with age. Keep the
    // texture on the cheek, away from the moving strips and tear film.
    float bag = eyeZ+.99-.133*eyeY*eyeY+.07*variation;
    float trough = exp(-13.*bag*bag-.59*eyeY*eyeY)*smoothstep(.37,.66,-eyeZ)*span;
    float fan = sin(26.*eyeZ/(.7+max(0.,eyeY))+.31*variation+seed);
    float corner = exp(-1.73*(eyeY-2.07)*(eyeY-2.07)-2.35*eyeZ*eyeZ);
    // Compression at the nose and the inner brow follows the same
    // attention and bite that move the skin. Do not bake in a smile.
    float focus = saturate(-GazeZ*3.8)*(1.-Lid);
    float pinch = u-.56-.12*(p.z-1.9);
    float browFold = exp(-21.*pinch*pinch-1.84*(p.z-1.9)*(p.z-1.9));
    // Let the shadow turn around the raised cheek toward the mouth.
    // The resting crease is shallow on young faces and deepens on a bite.
    float cheekLine = u-1.74+.41*(p.z+4.03)+.035*variation;
    float cheekEnd = p.z+5.32;
    float cheekFold = exp(-13.*cheekLine*cheekLine-1.63*cheekEnd*cheekEnd);
    float roll = cheekLine-.62;
    float cheekLight = exp(-2.6*roll*roll-.9*cheekEnd*cheekEnd);
    c *= 1.+.046*cheekLight*front;
    float lines = ((.12+.24*age)*trough+.16*age*corner*fan+(.064+.23*age)*fold)*front;
    lines += front*cheekFold*(.055+.17*age+.096*OpenJaw);
    lines += front*(.135*OpenJaw*fold+.12*focus*browFold);
    c *= 1.-lines;
    relief -= .082*lines*closeUp;
    Roughness = .59-.15*nose-.09*cheek-.19*mouth+.038*variation+.17*nostril+.049*pores;
    // A soft border, fine radial grooves and moisture on the lower lip.
    // Vary the two arcs independently. Follow the moving seam in
    // rest space and narrow both rolls into the contact at each end.
    float tipArc = exp(-6.2*(u-.56)*(u-.56));
    float taperLip = saturate(1.-.172*u*u);
    float heightTop = (.41+.11*tipArc+.13*frac(seed*3.7))*taperLip;
    float heightBase = (.49+.15*frac(seed*2.3))*taperLip;
    float edgeLip = max(seam-heightTop,-seam-heightBase);
    float vermilion = (1.-smoothstep(-.18,.14,edgeLip+.032*variation))*
                      (1.-smoothstep(1.85,2.36,u))*front;
    // The upper lip turns away from the light. End the crease
    // in two small dimples and break the highlight below the lower lip.
    float upperLip = smoothstep(-.08,.26,seam)*vermilion;
    float cornerLine = seam+.075+.11*(u-2.05);
    float dimple = exp(-6.9*(u-2.09)*(u-2.09)-17.*cornerLine*cornerLine)*front;
    float chinFold = exp(-.65*u*u-9.*(p.z+7.37)*(p.z+7.37))*front;
    c *= 1.-.22*upperLip-.36*dimple-.22*chinFold;
    relief -= closeUp*(.027*dimple+.012*chinFold);
    float lipPhase = 19.*p.y+1.18*sin(9.*p.y+seed)-2.6*seam*p.y+.41*variation;
    float grooves = cos(lipPhase)*(1.-smoothstep(.9,2.8,fwidth(lipPhase)));
    float lowerLip = smoothstep(.04,.36,-seam)*vermilion;
    c *= lerp(float3(1.,1.,1.),float3(1.18,.89,.93),vermilion);
    // Follow the paired peaks of the upper lip and the moist
    // centre of the lower lip without drawing across the corners.
    float bow = seam-heightTop+.045;
    float borderLight = exp(-81.*bow*bow-.47*u*u)*front;
    float wet = exp(-34.*(seam+.23)*(seam+.23)-.74*u*u)*front;
    c *= 1.+.13*vermilion*grooves+.078*borderLight+.081*wet;
    relief += closeUp*(.012*borderLight+.009*wet);
    relief += .010*vermilion*grooves*closeUp;
    Roughness = lerp(Roughness,.51+.047*grooves,lowerLip);
    Roughness = lerp(Roughness,.56+.035*grooves,upperLip)-.11*wet;
    // Sparse follicles rise at the nose and turn out along the ridge.
    // Stay on the deforming skin so there is no detached eyebrow strip.
    float t = (u-3.41)/2.42;
    float arch = saturate(1.-t*t);
    float bend = frac(Pigment*12.91+.41);
    float archZ = 1.06+.17*t+(.33+.29*bend)*arch+.11*sin(3.6*t-.52)
                 + .041*sin(3.2*p.y+seed);
    float h = p.z-archZ;
    float thick = (.34+.15*frac(Pigment*37.1))*sqrt(arch)*(1.-.38*t);
    float taper = smoothstep(-1.,-.68,t)*(1.-smoothstep(.78,1.,t));
    float sweep = smoothstep(-.97,.73,t);
    // Vary shaft inclination across the arch. Use two overlapping
    // families with irregular spacing so the brows don't read as combs.
    float lift = (.54+1.38*sweep)*h;
    float roots = 49.*(u-.39*sweep-lift)+2.6*sin(13.*u+seed)+1.9*variation;
    float tips = 37.*(u-.83*lift-.24*h*h)+2.*sin(17.*u+seed+2.*h);
    float hairs = .5+.29*sin(roots)+.21*sin(tips);
    float fuzz = 1.-smoothstep(.038,.125,px);
    float coverage = 1.-smoothstep(.07,1.23,abs(h+.05*variation+.064*fuzz*(hairs-.5))/max(.031,thick));
    float density = saturate(coverage*(.93+fuzz*(.88*(hairs-.5)+.21*variation)))*taper*front;
    float3 browHair = lerp(float3(.027,.012,.008),float3(.137,.063,.027),Pigment*Pigment);
    c = lerp(c,lerp(browHair,float3(.29,.24,.21),Grey*.67),density);
    relief += .015*density*(.73+.47*hairs*fuzz);
    Roughness = lerp(Roughness,.71,density);
    // Short vellus hairs soften the boundary before the thicker locks.
    float3 rootsTint = lerp(rootColour,float3(.38,.33,.28),Grey);
    c = lerp(c,rootsTint*(.83+.24*filament),fringe*.93);
    relief += .009*filament*fringe;
    Roughness = lerp(Roughness,.66,fringe);
    Scatter *= 1.-saturate(max(max(fringe,density),max(nostril,core)));
    // Never diffuse the contrast between lash and eye.
    if (RegionUV.x>.69 && RegionUV.x<1.) {
        Scatter = 0.;
        // The lid strips move. Their inner margins stay in rest space.
        float upper = step(0.,eyeZ);
        float lashHeight = eyeZ-lerp(-.51,.60,upper)*lidRim;
        float edge = smoothstep(-.07,.091,lerp(lashHeight,-lashHeight,upper));
        float lashes = sin(65.*eyeY+13.*lashHeight+1.2*sin(19.*eyeY));
        float weight = (1.-smoothstep(.035,.125,px))*closeUp;
        float lashLine = saturate(.98*edge+.18+.25*weight*lashes)*sqrt(lidRim);
        edge *= 1.-.87*Lid;
        // The two rims overlap during closure. Thin the underside
        // of the upper margin and soften the lower strip.
        float seal = smoothstep(.43,.94,Lid);
        lashLine *= 1.-.39*seal;
        c = lerp(c,skinScale*float3(.46,.233,.151),.40*seal);
        c = lerp(c,float3(.041,.016,.011),lashLine*upper);
        Scatter = .16*seal*(1.-lashLine*upper)*closeUp;
        c = lerp(c,skinScale*float3(.48,.219,.136),.42*edge*(1.-upper));
        relief += weight*.004*lashes*lashLine*upper;
        Roughness = lerp(Roughness,.42,edge*(1.-upper));
    }
} else {
    // Rigid limbs and feet use the ordinary UV band. Convert model
    // units to approximate skin scale before filtering the fine grain.
    float3 q = p*(length(p)>19.?float3(.12,.12,.32):float3(1.,1.,1.));
    float detail = 1.-smoothstep(.10,.42,max(length(ddx(q)),length(ddy(q))));
    float grain = 0.;
    if (detail>0.) grain = ValueNoise3D_ALU(q*6.73,false,1.);
    c *= 1.+.049*grain*detail;
    relief = .0027*grain*detail;
    Scatter = .23*detail;
    Roughness = .59;
}
float3 dx = ddx(World.xyz), dy = ddy(World.xyz);
float3 r1 = cross(dy,n), r2 = cross(n,dx);
float det = dot(dx,r1);
float3 gradient = ddx(relief)*r1 + ddy(relief)*r2;
Normal = normalize(n - sign(det)*gradient/max(abs(det),.00001));
return c;
