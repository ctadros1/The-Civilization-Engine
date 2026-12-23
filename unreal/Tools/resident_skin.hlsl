// Shared by both skin materials. Permute the existing 8-bit appearance
// value to avoid a simple light-to-dark ramp with hair colour. This is
// presentation only and makes no inference about ancestry or occupation.
float tone = frac((round(saturate(Pigment)*255.)*137.+39.)/256.);
float3 skinScale = lerp(float3(1.12,1.10,1.08),float3(.26,.17,.14),
                        tone*(.66+.34*tone));
