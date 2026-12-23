// Centimetres in world space. Fade the fine grit before it aliases in motion.
struct FInteriorGrain {
    float Hash(float2 p) {
        float3 q=frac(float3(p.xyx)*float3(.1031,.1030,.0973));
        q+=dot(q,q.yzx+33.33);
        return frac((q.x+q.y)*q.z);
    }
    float Layer(float2 p) {
        float2 a=floor(p), b=frac(p);
        b=b*b*(3.-2.*b);
        return lerp(lerp(Hash(a),Hash(a+float2(1,0)),b.x),
                    lerp(Hash(a+float2(0,1)),Hash(a+1.),b.x),b.y)-.5;
    }
};
FInteriorGrain g;
float2 p=Position.xy+Position.z*float2(.37,-.63);
float w=length(fwidth(p));
float2 r=float2(.8*p.x-.6*p.y,.6*p.x+.8*p.y);
float fines=saturate(1.-w*.8);
float dust=g.Layer(r*.018);
float grain=.37*dust+.33*g.Layer(p*.076)+.46*g.Layer(r*.29)*saturate(1.-w*.23)
           +.63*g.Layer(p*1.14)*fines;
float3 earth=Tint.rgb*(1.+grain+float3(.04,-.02,-.13)*dust);
#ifdef TCE_EARTH_FLOOR
#undef TCE_EARTH_FLOOR
// Centimetres relative to the room and its opening, continuous across bays.
// Negative second extent denotes a circular wall. A missing entry has zero spans.
if(WallLimits.x>0.) {
    float2 gap=WallLimits-abs(RoomXY);
    float edge=WallLimits.y<0.?WallLimits.x-length(RoomXY):min(gap.x,gap.y);
    float sill=1.-smoothstep(20.,53.,length(DoorXY*float2(.64,1.)));
    float scatter=g.Layer(p*.055)+.45*g.Layer(r*.18)*saturate(1.-.14*w);
    float rim=1.-smoothstep(6.,38.,edge+scatter*14.);
    float contact=1.-smoothstep(3.,15.,edge);
    float grit=g.Layer(r*.47)*saturate(1.-w*.37);
    earth*=1.24+float3(.13,.09,.03)*scatter+.34*grit;
    earth*=1.-(.32*rim+.31*contact)*(1.-sill);
    earth+=float3(.061,.042,.022)*sill*(.86+scatter+.28*grit);
}
#endif
return earth;
