// Translate three copies of each organic scan across a triangular lattice. The same
// offsets/weights serve color, roughness and normals; translation needs no normal rotation.
// Explicit unshifted derivatives prevent false coarse mips at lattice/hash boundaries.
struct GroundPatches {
    float2 UV, DX, DY, A, B, C;
    float3 Weights;
    float Blend;
    uint Hash(int2 cell) {
        uint h = uint(cell.x) * 73856093u ^ uint(cell.y) * 19349663u;
        h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
        return h;
    }
    float2 Offset(int2 cell) {
        uint h = Hash(cell);
        return float2(h & 65535u, h >> 16) / 65536.0;
    }
    float CoverNoise(float2 metres, float spacing) {
        // Match the cosmetic cover patches in ObserverEnvironment.cpp, not new biomass.
        float2 p = metres / spacing;
        int2 cell = int2(floor(p));
        float2 f = frac(p); f = f*f*(3.0-2.0*f);
        float4 v = float4(Hash(cell)&65535u, Hash(cell+int2(1,0))&65535u,
                          Hash(cell+int2(0,1))&65535u, Hash(cell+int2(1,1))&65535u) / 65535.0;
        return lerp(lerp(v.x,v.y,f.x),lerp(v.z,v.w,f.x),f.y);
    }
    void Init(float2 uv, float blend) {
        UV = uv; DX = ddx(uv); DY = ddy(uv); Blend = blend;
        // Equilateral triangles, 1.5 scan widths per edge; no stretching of the scan.
        float2 grid = float2(uv.x - uv.y * 0.577350269, uv.y * 1.154700538) / 1.5;
        int2 cell = int2(floor(grid));
        float2 f = frac(grid);
        if (f.x + f.y <= 1.0) {
            A = Offset(cell); B = Offset(cell + int2(1,0)); C = Offset(cell + int2(0,1));
            Weights = float3(1.0-f.x-f.y, f.x, f.y);
        } else {
            A = Offset(cell + int2(1,1)); B = Offset(cell + int2(0,1)); C = Offset(cell + int2(1,0));
            Weights = float3(f.x+f.y-1.0, 1.0-f.x, 1.0-f.y);
        }
        // Sharpen blends to retain scan contrast; all edges still have zero outside weight.
        Weights = pow(max(Weights, 0.0), 4.0);
        Weights /= max(dot(Weights, 1.0), 0.0001);
        A *= blend; B *= blend; C *= blend;
    }
    float4 Sample(Texture2D tex, SamplerState samplerState) {
        [branch] if (Blend < 0.5) return tex.SampleGrad(samplerState, UV, DX, DY);
        return tex.SampleGrad(samplerState, UV+A, DX, DY) * Weights.x
             + tex.SampleGrad(samplerState, UV+B, DX, DY) * Weights.y
             + tex.SampleGrad(samplerState, UV+C, DX, DY) * Weights.z;
    }
};
