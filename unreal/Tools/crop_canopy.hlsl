// Cosmetic variation in reflected light across a stand, independent of the
// mesh's two-metre lattice. Use the field surface's world-space hash.
struct Stand {
    float Value(int2 cell) {
        uint h = uint(cell.x) * 73856093u ^ uint(cell.y) * 19349663u;
        h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
        return float(h & 65535u) / 65535.0;
    }
    float Noise(float2 p) {
        int2 cell = int2(floor(p));
        float2 f = smoothstep(0.0, 1.0, frac(p));
        return lerp(lerp(Value(cell),Value(cell+int2(1,0)),f.x),
                    lerp(Value(cell+int2(0,1)),Value(cell+int2(1,1)),f.x),f.y) - .5;
    }
};
Stand stand;
float2 metres = Position.xy * .01;
float light = stand.Noise(metres / 6.4);
float tuft = stand.Noise(metres / 1.25);
// A looser stand shows the dry lower leaves along the true field
// boundary. The fine breakup follows the same clumps as the soil LOD.
float fringe = saturate(Margin * (1.05 + .85*tuft - .65*light));
float open = fringe * (1.0 - .28*saturate(Supply));
float3 leaves = Albedo.rgb * (1.0 + light * float3(.90,.58,.32) + tuft*.38);
return lerp(leaves, leaves * float3(1.25,.74,.60) * (1.+tuft*.46), open);
