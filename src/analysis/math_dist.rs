//! Pure-Rust probability distribution helpers for Student-t and F-distribution p-values.
//! Uses Lanczos `ln_gamma` and Lentz continued-fraction regularized incomplete beta `betai`.

pub(crate) fn ln_gamma(z: f64) -> f64 {
    const C: [f64; 9] = [
        0.99999999999980993, 676.5203681218851, -1259.1392167224028, 771.32342877765313,
        -176.61502916214059, 12.507343278686905, -0.13857109526572012, 9.9843695780195716e-6,
        1.5056327351493116e-7,
    ];
    if z < 0.5 {
        std::f64::consts::PI.ln() - (std::f64::consts::PI * z).sin().ln() - ln_gamma(1.0 - z)
    } else {
        let z1 = z - 1.0;
        let mut x = C[0];
        for (i, &c) in C.iter().enumerate().skip(1) { x += c / (z1 + i as f64); }
        let t = z1 + 7.5;
        0.5 * (2.0 * std::f64::consts::PI).ln() + (z1 + 0.5) * t.ln() - t + x.ln()
    }
}

fn betacf(a: f64, b: f64, x: f64) -> f64 {
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let (mut c, mut d) = (1.0, 1.0 - qab * x / qap);
    if d.abs() < 1e-30 { d = 1e-30; }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=200 {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;
        let aa = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d; if d.abs() < 1e-30 { d = 1e-30; }
        c = 1.0 + aa / c; if c.abs() < 1e-30 { c = 1e-30; }
        d = 1.0 / d; h *= d * c;
        let aa2 = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa2 * d; if d.abs() < 1e-30 { d = 1e-30; }
        c = 1.0 + aa2 / c; if c.abs() < 1e-30 { c = 1e-30; }
        d = 1.0 / d;
        let del = d * c; h *= del;
        if (del - 1.0).abs() < 1e-10 { break; }
    }
    h
}

pub(crate) fn betai(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    if x >= 1.0 { return 1.0; }
    let bt = (ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) { bt * betacf(a, b, x) / a } else { 1.0 - bt * betacf(b, a, 1.0 - x) / b }
}

pub(crate) fn t_two_tailed_p(t: f64, df: f64) -> f64 {
    if df <= 0.0 || !t.is_finite() { return 1.0; }
    betai(0.5 * df, 0.5, df / (df + t * t)).clamp(0.0, 1.0)
}

pub(crate) fn f_upper_p(f: f64, d1: f64, d2: f64) -> f64 {
    if f <= 0.0 || d1 <= 0.0 || d2 <= 0.0 || !f.is_finite() { return 1.0; }
    betai(0.5 * d2, 0.5 * d1, d2 / (d2 + d1 * f)).clamp(0.0, 1.0)
}

pub(crate) fn mean_var(xs: &[f64]) -> (f64, f64) {
    let n = xs.len() as f64;
    let m = xs.iter().sum::<f64>() / n;
    let v = if xs.len() > 1 { xs.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0) } else { 0.0 };
    (m, v)
}

/// Two-tailed p-value from standard Normal Z-score (Abramowitz & Stegun 7.1.26 erfc approx).
pub(crate) fn normal_two_tailed_p(z: f64) -> f64 {
    if !z.is_finite() { return 1.0; }
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    (poly * (-x * x).exp()).clamp(0.0, 1.0)
}

/// Upper-tail Chi-Square p-value via regularized incomplete gamma Q(df/2, chi2/2).
pub(crate) fn chi2_upper_p(chi2: f64, df: f64) -> f64 {
    if chi2 <= 0.0 || df <= 0.0 || !chi2.is_finite() { return 1.0; }
    let (a, x) = (0.5 * df, 0.5 * chi2);
    let gln = ln_gamma(a);
    if x < a + 1.0 {
        let (mut ap, mut sum, mut del) = (a, 1.0 / a, 1.0 / a);
        for _ in 0..200 {
            ap += 1.0; del *= x / ap; sum += del;
            if del.abs() < sum.abs() * 1e-10 { break; }
        }
        (1.0 - sum * (-x + a * x.ln() - gln).exp()).clamp(0.0, 1.0)
    } else {
        let (mut b, mut c, mut d) = (x + 1.0 - a, 1e30, 1.0 / (x + 1.0 - a));
        let mut h = d;
        for i in 1..=200 {
            let an = -(i as f64) * (i as f64 - a);
            b += 2.0; d = an * d + b; if d.abs() < 1e-30 { d = 1e-30; }
            c = b + an / c; if c.abs() < 1e-30 { c = 1e-30; }
            d = 1.0 / d; let del = d * c; h *= del;
            if (del - 1.0).abs() < 1e-10 { break; }
        }
        ((-x + a * x.ln() - gln).exp() * h).clamp(0.0, 1.0)
    }
}

/// Invert a small square matrix (k x k) via Gauss-Jordan elimination with partial pivoting.
pub(crate) fn invert_matrix(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut aug = vec![vec![0.0; 2 * n]; n];
    for i in 0..n {
        for j in 0..n { aug[i][j] = a[i][j]; }
        aug[i][n + i] = 1.0;
    }
    for i in 0..n {
        let mut piv = i;
        for r in (i + 1)..n { if aug[r][i].abs() > aug[piv][i].abs() { piv = r; } }
        if aug[piv][i].abs() < 1e-12 { return None; }
        aug.swap(i, piv);
        let div = aug[i][i];
        for j in 0..(2 * n) { aug[i][j] /= div; }
        for r in 0..n {
            if r == i { continue; }
            let f = aug[r][i];
            for j in 0..(2 * n) { aug[r][j] -= f * aug[i][j]; }
        }
    }
    Some(aug.into_iter().map(|row| row[n..].to_vec()).collect())
}
