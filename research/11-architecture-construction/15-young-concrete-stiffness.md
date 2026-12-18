# How stiff young concrete is: the modulus of elasticity by age, for The Civilization Engine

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
4. **Not modelled:** creep at early loading (a young member creeps more; the kernel's φ is one figure per material), shrinkage, temperature and cement type beyond what a content curve gives.
