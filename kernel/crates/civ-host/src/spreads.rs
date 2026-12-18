//! A gate's difference graded by both sides' spreads, beside its tolerance (§8 37, sixteenth): the
//! notables' gate's grade, shared with Gates B and C.
//!
//! Each side is a mean and standard deviation over its runs. The difference of the means over
//! the standard error both sides' spreads and run counts give is Welch's t; a difference is beyond
//! what the runs detect when |t| is above the gate's calibration rule, its `CALIBRATION_SIGMAS`
//! standard errors. The grade is read beside the tolerance, never in its place: no gate's pass
//! reads it.

/// Mean and standard deviation (with Bessel's correction).
pub(crate) fn spread(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    if xs.is_empty() {
        return (0.0, 0.0);
    }
    let mean = xs.iter().sum::<f64>() / n;
    if xs.len() < 2 {
        return (mean, 0.0);
    }
    let var = xs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0);
    (mean, var.sqrt())
}

/// One difference graded by both sides' spreads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Grade {
    /// Welch's t: the difference of the means over the standard error both sides give (none when
    /// neither side varies).
    pub t: Option<f64>,
    /// The least difference, as a share of the scale, that `sigmas` of those standard errors
    /// would tell from none: what the runs can detect.
    pub detectable: f64,
    /// Whether the difference is beyond it (|t| above `sigmas`).
    pub beyond: bool,
}

/// Grades the difference of `other`'s mean from `base`'s, each a mean and standard deviation over
/// that many runs, as a share of `scale`, at `sigmas` standard errors.
pub(crate) fn grade(
    (base, base_runs): ((f64, f64), usize),
    (other, other_runs): ((f64, f64), usize),
    scale: f64,
    sigmas: f64,
) -> Grade {
    let (n1, n2) = (base_runs.max(1) as f64, other_runs.max(1) as f64);
    let se = (base.1.powi(2) / n1 + other.1.powi(2) / n2).sqrt();
    let t = (se > 0.0).then(|| (other.0 - base.0) / se);
    let detectable = sigmas * se / scale;
    let difference = (other.0 - base.0) / scale;
    Grade {
        t,
        detectable,
        beyond: difference.abs() > detectable,
    }
}

/// One comparison as the sentence reads it.
pub(crate) struct Graded {
    /// "fixture 1's proposals".
    pub name: String,
    /// The difference of the means, as a share of the scale.
    pub difference: Option<f64>,
    /// What the runs detect, as a share of the scale.
    pub detectable: Option<f64>,
    /// Whether the difference is beyond it; none where it could not be graded.
    pub beyond: Option<bool>,
    /// Whether it is within its tolerance.
    pub pass: bool,
}

/// The comparisons graded by both sides' spreads in one sentence, beside the tolerances' verdict:
/// those beyond what the runs detect, those out of tolerance yet within it (a difference the runs
/// cannot tell from noise), and any that could not be graded (a side with fewer than two runs).
pub(crate) fn words(graded: &[Graded]) -> String {
    let pct = |v: Option<f64>| v.map_or("-".to_owned(), |v| format!("{:.1} %", 100.0 * v));
    let beyond: Vec<String> = graded
        .iter()
        .filter(|c| c.beyond == Some(true))
        .map(|c| {
            format!(
                "{} ({}, detects {})",
                c.name,
                c.difference
                    .map_or("-".to_owned(), |d| format!("{:+.1} %", 100.0 * d)),
                pct(c.detectable)
            )
        })
        .collect();
    let noise: Vec<String> = graded
        .iter()
        .filter(|c| !c.pass && c.beyond == Some(false))
        .map(|c| format!("{} (detects {})", c.name, pct(c.detectable)))
        .collect();
    let ungraded: Vec<String> = graded
        .iter()
        .filter(|c| c.beyond.is_none())
        .map(|c| c.name.clone())
        .collect();
    let mut words = if beyond.is_empty() {
        "By both runs' spreads, no difference is beyond what the runs detect".to_owned()
    } else {
        format!(
            "By both runs' spreads, {} beyond what the runs detect: {}",
            if beyond.len() == 1 {
                "1 difference is".to_owned()
            } else {
                format!("{} differences are", beyond.len())
            },
            list(&beyond)
        )
    };
    if !noise.is_empty() {
        words.push_str(&format!(
            "; out of tolerance but within what the runs detect: {}",
            list(&noise)
        ));
    }
    if !ungraded.is_empty() {
        words.push_str(&format!(
            "; not graded, a side having fewer than two runs: {}",
            list(&ungraded)
        ));
    }
    words.push_str(". Read beside the tolerances, which alone decide.");
    words
}

/// "a", "a and b", "a, b and c".
fn list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
