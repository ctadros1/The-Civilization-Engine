# Lightning on buildings: how often a building is struck and how often a strike burns it, for The Civilization Engine

## Executive conclusion

**No historical source gives a lightning fire rate for a village. Engineers' risk method gives a strike rate for any building from its size and the local flash density, and modern fire counts bound how often a strike burns a house.** This short note answers plan §8, question 32, item 8. ADR-0022 left lightning out of M6b because "no source gives a rate", and `docs/briefs/m6-fire.md`'s open question 1 waits on one.

1. **A building's strikes a year are the ground flash density times its collection area.** IEC 62305-2 (lightning protection, risk management) assesses the dangerous events a year as `N_D = N_G × A_D × C_D × 10⁻⁶`:
   - `N_G` is the ground flash density, cloud-to-ground flashes a square kilometre a year.
   - `A_D` is the collection area, square metres. For an isolated rectangular building of length `L`, width `W` and height `H`, it is `L·W + 2·3H·(L + W) + π·(3H)²`: the ground within three times its height of the building.
   - `C_D` is a location factor: 1 for a building standing alone, lower among objects as tall or taller.
   - The formula's form is the standard's, as its previews and manufacturers' manuals quote it. The `C_D` values (about 0.5 among buildings of the same height, 0.25 among taller ones) are from memory and should be checked against the standard before they are built on (*uncertain*).
2. **Ground flash density is a few flashes a square kilometre a year over temperate land.**
   - Satellites count about 44 ± 5 flashes a second worldwide, about 1.4 billion a year, ten times as many over land as over sea (OTD, Christian et al. 2003).
   - The densest land, the Congo basin, has 30 to 80 flashes a square kilometre a year, and local maxima about 150 (LIS/OTD climatology).
   - These count all flashes; only some reach the ground. That about a quarter do, and that temperate Europe and North America have about 0.5 to 4 ground flashes a square kilometre a year, are my priors from memory, not from a source read here (*uncertain*). A world's `N_G` belongs in content as a climate parameter, not a constant.
3. **A small hut is struck about once in fifteen hundred years; a village of a hundred huts about once in fifteen.** My arithmetic:
   - A round hut of 3 m radius standing about 4 m high collects the ground within 12 m of its wall: `π × (3 + 12)² ≈ 710 m²`.
   - At `N_G = 2` and `C_D = 0.5` (in a village), that is `2 × 710 × 0.5 × 10⁻⁶ ≈ 7 × 10⁻⁴` strikes a year.
   - A hundred huts take about 0.07 strikes a year, one every 14 years or so. A longhouse or a granary on posts, taller and longer, collects several times a hut's area.
4. **Of the strikes on modern houses, about one in a hundred starts a reported fire; thatch burns far more readily.**
   - Lightning starts about 4,400 house fires a year in the United States (National Weather Service).
   - Against roughly 140 million homes (my prior), that is about 3 × 10⁻⁵ fires a house a year. A modern house of 15 × 10 m and 6 m high has `A_D ≈ 2,070 m²`; at `N_G` of 2 to 4 and `C_D = 0.5` it is struck about 2 to 4 × 10⁻³ times a year. So about 1 % of strikes start a reported fire (my arithmetic, *uncertain*: both `N_G` and the housing stock are priors).
   - No per-strike figure for thatch was found. Fire services in thatch counties name lightning among the causes of thatch fires, behind chimneys and sparks (Suffolk, Cheshire). About 1.5 % of thatched properties in the UK and Ireland suffer fire damage each year from all causes (an insurer's figure quoted in search results, not a primary count). A dry thatch roof is fuel at the point of strike, so a share of a half or more is a reasonable tuning prior; a wet one much less.
5. **Strikes come with thunderstorms, which the kernel's weather does not yet name.** It already has wet days, daily temperatures, gusts and a fuel moisture. A plausible tie (a design prior) is to put a year's flashes on its warm wet days, weighted by warmth, so that lightning falls in summer storms and finds dry thatch only when a storm comes after a dry spell.

## What this means for the kernel

- **The rate exists and is small.** A village of about a hundred huts would see a lightning fire about once in 20 to 40 years: rare, but within a 50-year world. It would not change the fire rates that hearths and ovens set. It would add the fire no one lit, for which no one is to blame (ADR-0016's rule of harm needs someone blamed).
- **Nothing in it is scripted.** Whether a building is struck follows its height, its neighbours and the day's weather; whether it burns follows its roof and the fuel moisture. A taller building draws more strikes, so a tower or a granary on posts becomes the one struck, and a rule or a lightning rod (much later) has something to answer.
- **What content would carry:** a ground flash density for each climate (tuning, 0.5 to 4 for temperate worlds), the location factor's table, and an ignition share by covering, when struck and dry. The geometry is the building's own.
- **Not decided here.** Whether to build it, and when, is a plan item. ADR-0022's "Revisit when" reads "a source gives a lightning rate"; this note gives a method and an order of magnitude, not a measured village rate.

## Sources

- IEC 62305-2, *Protection against lightning, Part 2: Risk management*, Annex A.2 (the average annual number of dangerous events; the collection area). Previews: [IEC webstore](https://webstore.iec.ch/en/publication/6794), [ANSI preview, edition 2.0](https://webstore.ansi.org/preview-pages/IEC/preview_iec62305-2%7Bed2.0%7Den.pdf), [VDE preview, edition 3.0](https://vde-verlag.de/iec-normen/preview-pdf/info_iec62305-2{ed3.0}b.pdf).
- Christian, H. J. et al. 2003, "Global frequency and distribution of lightning as observed from space by the Optical Transient Detector", *Journal of Geophysical Research* 108 (D1): [NASA GHRC copy](https://ghrc.nsstc.nasa.gov/pub/doc/preservation/lis/documents/otd/instrument_description/GlobalFreqDistLightningObsfromSpacebyOTD.pdf).
- NASA, LIS/OTD flash climatology: [Global Lightning Flash Rate Density](https://svs.gsfc.nasa.gov/3144); [Earth Observatory, Global Lightning Activity](https://earthobservatory.nasa.gov/images/85600/global-lightning-activity).
- National Weather Service, [Lightning fires](https://www.weather.gov/safety/lightning-fires).
- Suffolk Fire and Rescue, [Thatch fire safety leaflet](https://www.suffolk.gov.uk/asset-library/Thatch-Fire-Safety-Leaflet-March-2017.pdf); Cheshire Fire and Rescue, [Thatched buildings](https://www.cheshirefire.gov.uk/your-safety/home-safety/thatched-buildings).
