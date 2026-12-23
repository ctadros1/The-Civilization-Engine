// Reuse the portrait and tunic inputs at crowd distance. Filter
// out the weave, small locks and fine skin features at this scale.
#if defined(TCE_CITIZEN)
// Hip sits 27 cm below the body centre. Project the same 10.8 to
// 15.8 cm belt and 53 cm neck binding onto the 65 cm proxy.
float height = Rest.z*.65+27.;
float footprint = max(.2,.5*fwidth(height));
float belt = 1.-smoothstep(2.5-footprint,2.5+footprint,abs(height-13.3));
float neck = smoothstep(51.-footprint,51.+footprint,height);
float3 dyed = lerp(float3(.081,.142,.145),float3(.49,.30,.15),Pigment);
float3 cloth = float3(.88,.84,.76)*(1.-.34*neck);
return dyed*lerp(cloth,float3(.24,.16,.09),belt);
#elif defined(TCE_LIMB)
// The unbent proxy spans shoulder to hand. The upper third is the
// short sleeve. A negative dye marks bare legs. Zero is
// a valid sleeve dye.
float arm = step(0.,SleeveDye);
float along = Rest.z*.01+.5;
float width = max(.012,.5*fwidth(along));
float sleeve = arm*(1.-smoothstep(.34-width,.34+width,along));
float cuff = smoothstep(.27-width,.27+width,along);
float3 dyed = lerp(float3(.081,.142,.145),float3(.49,.30,.15),saturate(SleeveDye));
float3 cloth = lerp(float3(.88,.84,.76),float3(.51,.41,.30),cuff)*dyed;
return lerp(skinScale*float3(.426,.212,.128),cloth,sleeve);
#elif defined(TCE_HEAD)
// Local space of the sphere (50 cm radius). Forward is X. Let the
// hairline fall towards the nape as on the detailed portrait.
float3 p = Rest.xyz*.02;
float edge = -.12+.58*max(0.,p.x)+.36*min(0.,p.x);
float cap = smoothstep(edge-.085,edge+.085,p.z);
float3 hair = lerp(float3(.019,.009,.005),float3(.21,.094,.035),Pigment*Pigment);
hair = lerp(hair,float3(.40,.35,.30),smoothstep(.08,.91,Grey));
return lerp(skinScale*float3(.426,.212,.128),hair,cap);
#endif
