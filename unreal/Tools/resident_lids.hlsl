// Shared between the lid vertices and the exposed surface of the eye.
// Signed distance towards the temple, in units of half the opening.
float lidT = (abs(Rest.y)-3.2)/1.49;
float lidRim = pow(saturate(1.-lidT*lidT),.67);
float lidShape = frac(Pigment*19.37+.83);
float lidSeam = -.19-.045*lidT;
// At rest the upper lid sits over the iris. The lift follows
// an upward look without pulling the two corners apart.
float lidFollow = min(0.,GazeZ)*.78+max(0.,GazeZ)*.43;
float hood = (.086-.036*lidShape)*lidRim;
// Let the apex move toward the pupil. The outer fold settles
// toward the corner. Both rims converge on the same blink seam.
float lidAcross = clamp(sign(Rest.y)*GazeY,-.37,.31);
float archWeight = 1.-smoothstep(.54,.86,abs(lidT));
float sweepLid = lidT*lidAcross*archWeight;
float rollLid = (.044-.035*lidShape-.177*lidT*lidT-.042*lidT)*archWeight;
// The lower rim cups the globe and rises into the outer corner.
// Let it relax when looking down. Preserve the canthi and blink seam.
float openLid = smoothstep(-.24,-.08,GazeZ);
float cup = (.021+.14*lidT*lidT+.041*lidT)*archWeight*(.4+.6*openLid);
float drape = (.022+.041*lidShape)*archWeight;
float upperEdge = lerp(.364+.086*lidShape-.095*lidT+.09*lidT*lidT+lidFollow-hood-drape
                       +rollLid+.33*sweepLid,lidSeam,Lid);
float lowerEdge = lerp(-.319-.065*lidShape-.073*lidT-.056*lidT*lidT+.13*lidFollow+cup
                       -.10*sweepLid,lidSeam,Lid);
