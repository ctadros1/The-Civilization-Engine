// Centimetres; Wind is the kernel's downwind vector in metres per second.
// All four tree surfaces use the same continuous bend. Basal scan and roots stay fixed.
float speed = length(Wind.xy);
float height = max(Position.z - RootZ - 100.0, 0.0);
float flex = saturate(height / max(TreeHeight - 100.0, 1.0));
float2 direction = Wind.xy / max(speed, 0.001);
float phase = Time * 0.85 - dot(Position.xy, direction) * 0.0015;
float gust = 0.55 + 0.30 * sin(phase) + 0.15 * sin(phase * 1.73);
float nearWeight = 1.0 - smoothstep(8000.0, 12000.0, distance(Position, Camera));
float bend = nearWeight * min(45.0, speed * TreeHeight * 0.006) * flex * flex * gust;
return float3(direction * bend, -0.5 * bend * bend / max(height, 1.0));
