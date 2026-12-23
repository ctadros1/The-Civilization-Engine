# How stiff young concrete is: the modulus of elasticity by age, and creep at early loading, for The Civilization Engine

## Executive conclusion

**Concrete gains its stiffness faster than its strength: at any age its modulus is about the square root of its share of its 28-day strength, times its 28-day modulus.** This short note was written for one gap (plan §8 37, seventeenth item; ADR-0037's last unblocked deferral, "young concrete's stiffness in buckling and the sway", left because "no report gives a modulus by age"). It reads the design codes' time-dependent modulus, briefly (plan §1: plausible, not proven). Its findings:

1. **The codes tie the modulus at an age to the strength at that age.** ACI 209R-92 computes the modulus at age *t* from the strength at *t* by its Eq. 2-5, `E_ct = g_ct · (w³ · f'c(t))^½`, so `E(t) / E(28) = (f'c(t) / f'c(28))^½`. CEB-FIP Model Code 1990 writes it `E_ci(t) = β_E(t) · E_ci`, with `β_E(t) = β_cc(t)^0.5`, the same power. Eurocode 2 (EN 1992-1-1 §3.1.3) uses `E_cm(t) = (f_cm(t) / f_cm)^0.3 · E_cm`, a stiffer young concrete.
2. **The strength curve the kernel already uses is ACI 209R-92's.** Its moist-cured Type I curve `f'c(t) = t / (4.0 + 0.85 t) · f'c(28)` (Table 2.2.1: a = 4.0, b = 0.85; steam-cured or Type III cement gain faster) is the kernel's `Cast` curve (ADR-0037 §4, as built, 2026-11-01). Taking the modulus from the same report keeps one source for both.
3. **So, at the kernel's stripping age of 7 days,** the strength share is 0.70 and the stiffness share 0.84 (ACI and MC90) or 0.90 (EC2); at 14 days 0.88 and 0.94; at 28 days both are whole.

Throughout, **measured** findings are kept apart from **estimates** and **proposed TCE rules**. The equations were reached through secondary sources in this session (software documentation and a code-comparison notebook that implement them), not the standards' own pages; they are marked (*secondary*). The square-root form is the long-standing basis of the ACI modulus (ACI 318's `E_c = 57,000 √f'c` psi), so the conclusion does not rest on one reading.

---

## 1. The strength by age (what the kernel has)

**Code (empirical fit).** ACI 209R-92 §2.2 gives the compressive strength at age *t* days as `f'c(t) = t / (a + b·t) · f'c(28)`, with, from its Table 2.2.1 (*secondary*: [WSDOT PGSuper's material models](https://wsdot.wa.gov/eesc/bridge/software/Documentation/PGSuper/8.0/tg_time_dependent_material_models.html)):

| Curing | Cement | a (days) | b |
|---|---|---|---|
| Moist | Type I | 4.0 | 0.85 |
| Moist | Type III | 2.3 | 0.92 |
| Steam | Type I | 1.0 | 0.95 |
| Steam | Type III | 0.7 | 0.98 |

Research 11-14 §2.1 gives 0.74 of the 28-day strength at 7 days; the moist Type I curve gives 0.70. The kernel's concrete good authors this curve with a 7-day stripping age (content API 217).

## 2. The modulus by age

**Code (empirical fit).**
- **ACI 209R-92 Eq. 2-5:** `E_ct = g_ct · [w³ · f'c(t)]^½`, the modulus at age *t* from the unit weight *w* and the strength at *t* (*secondary*: PGSuper's documentation names Eq. 2-5 and its constant `g_ct = 33`, the inch-pound form, which for normal-weight concrete gives ACI 318's `57,000 √f'c` psi). At one unit weight, `E(t)/E(28) = (f'c(t)/f'c(28))^½`.
- **CEB-FIP Model Code 1990 Eq. 2.1-57/58:** `E_ci(t) = β_E(t) · E_ci`, `β_E(t) = [β_cc(t)]^0.5`, with `β_cc(t) = exp{s [1 − (28/t)^½]}`, s = 0.20 to 0.38 by cement (*secondary*: [a code-comparison notebook](https://observablehq.com/@seherdilek/time-effect-on-elastic-modulus-code-comparison) implementing it). The power is ACI's; the strength curve differs.
- **Eurocode 2, EN 1992-1-1 §3.1.3(3):** `E_cm(t) = (f_cm(t)/f_cm)^0.3 · E_cm`, the power taken from its 28-day relation `E_cm = 22 (f_cm/10)^0.3` GPa (*secondary*: the same notebook).

**Why the modulus leads the strength.** Every code relates the modulus to a power of the strength below one (0.5 or 0.3), so a young concrete is relatively stiffer than it is strong. The codes' relations are fits to tests of concretes at different strengths, applied to the same concrete at different ages; the notebook's comparison shows MC90's young modulus a little below EC2's for the same strength curve.

| Age (days) | Strength share (ACI 209, moist I) | Stiffness, power 0.5 (ACI, MC90) | Stiffness, power 0.3 (EC2) |
|---|---|---|---|
| 7 | 0.704 | 0.839 | 0.900 |
| 14 | 0.881 | 0.939 | 0.963 |
| 21 | 0.961 | 0.980 | 0.988 |
| 28 | 1.000 (the curve reaches 1 at about 27 days) | 1.000 | 1.000 |

## 3. What it changes in a frame

**Engineering (standard mechanics).** Euler buckling of a post, a beam's deflection and a storey's sway under a lateral shear are each in proportion to the modulus (`π² E I / L²`, `5 w L⁴ / 384 E I`, `12 E I / h³`). So at 7 days a cast post buckles at 0.84 of its cured load (where its crushing strength is at 0.70), a joist sags 1/0.84 = 1.19 times as far, and a frame sways 1.19 times as far in the same gust.

## 4. Proposed TCE rules

1. **A cast member's stiffness at an age is its full stiffness times its strength share to the power 0.5** (ACI 209R-92 Eq. 2-5, with the strength curve already taken from the same report; MC90 agrees). In its forms it is carried, as for strength: share 1.
2. **The power is a constant of the kernel, not content.** Both codes that share the kernel's curve's form give 0.5; EC2's 0.3 is recorded as the stiffer reading. Content gives the curve per good already; a power per good would add a key no content needs yet.
3. **It applies wherever the checks read a member at its age:** the daily check's buckling and sag, and the sway of a frame of more than four storeys (ADR-0042 §4). The shaking's check reads strength only, so it is unchanged.
4. **Not modelled:** shrinkage, temperature and cement type beyond what a content curve gives. Creep at early loading was listed here at first; §5 (2026-12-23) adds it.

---

## 5. Creep at early loading (added 2026-12-23)

**Why.** The kernel keeps one creep coefficient φ per material: a member under load carried for years bends `1 + φ` times as far as at first. A young concrete creeps more: the same load put on at a week goes further in time than one put on at a month. This section was added for the "Not yet" of the young-stiffness slice (plan §7, ADR-0037's last unblocked deferral: "a young member's greater creep under early load").

**Code (empirical fit).**
- **ACI 209R-92**, as restated in ACI 209.2R-08 Appendix A (Eq. A-18 to A-23): `φ(t, t_o) = (t − t_o)^ψ / (d + (t − t_o)^ψ) · φ_u`, with `φ_u = 2.35 γ_c` and, "for ages at application of load greater than 7 days for moist-cured concrete or greater than 1 to 3 days for steam-cured concrete", the age-of-loading factor `γ_c,to = 1.25 t_o^−0.118` for moist curing (Eq. A-22) and `1.13 t_o^−0.094` for steam curing (Eq. A-23), `t_o` the age at loading in days. 2.35 is its average ultimate coefficient at the standard conditions, among them loading at 7 days (`1.25 · 7^−0.118 = 0.994`). (Read from ACI 209.2R-08's own text in this session; the 1992 report's equation numbers, 2-11 and 2-12, are as WSDOT's PGSuper documentation names them, *secondary*.)
- **CEB-FIP Model Code 1990**, as ACI 209.2R-08 restates it (Eq. A-75, A-78): the notional coefficient carries `β(t_o) = 1 / (0.1 + (t_o/t_1)^0.2)`, `t_1` = 1 day, a steeper fall with age at loading. Eurocode 2 (Annex B) has the same `β(t_0)`.

| Age at loading (days) | ACI 209R-92 moist, `(28/t_o)^0.118` | MC90 and EC2, `β(t_o)/β(28)` | φ for the core's 2.0, by ACI |
|---|---|---|---|
| 7 | 1.178 | 1.299 | 2.36 |
| 14 | 1.085 | 1.140 | 2.17 |
| 21 | 1.035 | 1.056 | 2.07 |
| 28 | 1.000 | 1.000 | 2.00 |

**What it means for the core's φ (estimate).** ACI's average ultimate coefficient at a 28-day loading is `2.35 × 1.25 × 28^−0.118 = 1.98`, so the core concrete's φ of 2.0, a design prior, reads as the coefficient of a member loaded at 28 days, and at the kernel's 7-day stripping age it is ACI's own 2.35. Loaded later than 28 days, ACI's factor goes on falling (0.62 of the 7-day figure at a year).

**Proposed TCE rules.**
1. **A cast member read at an age of `t` days from its stripping until 28 days creeps `φ · (28 / t)^0.118`**, ACI 209R-92's moist-curing factor taken relative to 28 days, the age whose strength and stiffness the content gives; from 28 days on, `φ` as authored. In its forms it is carried, so as at full (as for strength and stiffness, §4).
2. **The kernel keeps no history of when a load came on,** so the daily check reads the day's load as put on at the member's age that day, as it reads the member's strength and stiffness at that age. A load put on young and still carried later is then read with the later, smaller coefficient: the check reads how near the member is to failing under what it carries now, not the deflection it has gathered.
3. **Past 28 days, no less creep.** The fall of creep with later loading is left out, as the strength curve is held at its 28-day figure: the content's φ stands for any member loaded from 28 days on.
4. **ACI's form, not MC90's,** to keep one report for the strength, the stiffness and the creep; MC90's steeper `β(t_o)` (1.30 at a week against 1.18) is recorded as the stronger reading. The power and the 28 days are constants of the kernel, as the stiffness power is (§4 rule 2).
5. **Not modelled:** creep's growth in time after loading (the check takes the ultimate figure at once, as before), steam curing's factor (no content cures by steam), humidity and member size.

Sources for this section: [ACI 209.2R-08, Guide for Modeling and Calculating Shrinkage and Creep in Hardened Concrete, Appendix A](https://alientechnologies.ru/wp-content/uploads/ACI-209.2R-08.pdf) (a copy; its Appendix A restates ACI 209R-92 and CEB MC90); [WSDOT PGSuper, time-dependent material models](https://wsdot.wa.gov/eesc/bridge/software/Documentation/PGSuper/8.0/tg_time_dependent_material_models.html) (*secondary*, for the 1992 equation numbers).
