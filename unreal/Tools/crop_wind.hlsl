// Positions and displacements are centimetres. Wind is the kernel's downwind vector in m/s.
float speed = length(Wind.xy);
float2 direction = Wind.xy / max(speed, 0.001);
// Measure up the planted stem. A tilted patch's high edge is still a root.
float height = max(Rest.z * HeightScale, 0.0);
float flex = saturate(height * 0.01);
float phase = Time * (1.35 + min(speed * 0.10, 1.15)) - dot(Position.xy, direction) * 0.014;
float crossPhase = dot(Position.xy, float2(-direction.y, direction.x)) * 0.009;
float gust = 0.57 + 0.30 * sin(phase) + 0.13 * sin(phase * 1.7 + crossPhase);
float nearWeight = 1.0 - smoothstep(3500.0, 5000.0, distance(Position, Camera));
float bend = nearWeight * min(17.0, speed * 1.8) * flex * flex * gust;
// Four bilinear quadrants around the planted pivot. Use the same fade as
// wind so the distant mesh meets the fitted plane before WPO switches off.
float2 q = clamp(Rest.xy / 50.0, -1.0, 1.0);
float3 weights = float3(max(-q.x,0.0),1.0-abs(q.x),max(q.x,0.0));
float3 rows = float3(dot(weights,float3(Hsw,Hs,Hse)),dot(weights,float3(Hw,0,He)),dot(weights,float3(Hnw,Hn,Hne)));
float relief = dot(rows,float3(max(-q.y,0.0),1.0-abs(q.y),max(q.y,0.0)));
// Positions are the rendered body and wrist centres in world cm. The
// radius is zero for unused slots, including the static stubble material.
// Keep the root anchored and return smoothly to wind alone outside reach.
float2 offset = direction * bend;
float sink = 0.5 * bend * bend / max(height, 1.0);
[branch] if (CropContact0.z > 0.0 && distance(Position, Camera) < 2400.0 && height > 0.0)
{
    float3 contacts[8] = { CropContact0.xyz, CropContact1.xyz, CropContact2.xyz, CropContact3.xyz,
                           CropContact4.xyz, CropContact5.xyz, CropContact6.xyz, CropContact7.xyz };
    float2 push = 0.0;
    float pressure = 0.0;
    [unroll] for (int i = 0; i < 8; ++i)
    {
        float2 delta = Position.xy - contacts[i].xy;
        float radius = contacts[i].z;
        float d2 = dot(delta, delta);
        [branch] if (d2 < radius * radius)
        {
            float d = sqrt(d2);
            float force = 1.0 - smoothstep(0.0, radius, d);
            float strength = force * min(1.0, radius / 56.0);
            push += delta * (strength / max(d, 9.0));
            pressure = max(pressure, strength);
        }
    }
    float influence = 1.0 - smoothstep(1400.0, 2400.0, distance(Position, Camera));
    float give = influence * smoothstep(0.0, 92.0, height);
    offset = lerp(offset, 32.0 * push / max(1.0, length(push)), give * saturate(pressure * 2.0));
    sink += give * pressure * min(31.0, height * 0.42);
}
// Shorter, uneven tips at the worked perimeter. Preserve root contact,
// avoid a second displacement under a passing foot and fade with the wind.
float fringe = saturate(Margin) * nearWeight;
float strand = sin(dot(Position.xy,float2(.041,.079)));
sink = max(sink, fringe * min(20.,height * (.21+.07*strand)));
return float3(offset, relief * nearWeight - sink);
