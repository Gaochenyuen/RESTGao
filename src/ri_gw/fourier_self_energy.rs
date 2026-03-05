pub fn fourier_series(
    sin_coeff: &Vec<f64>,
    cos_coeff: &Vec<f64>,
    powers: usize,
    x: f64
) -> f64 {

    assert!(sin_coeff.len() == cos_coeff.len());
    assert!(sin_coeff.len() == powers);

    (1..=powers).fold(0.0, |acc, k| {
        let kf = k as f64;
        acc + sin_coeff[k-1]*(x*kf).sin()
            + cos_coeff[k-1]*(x*kf).cos()
    })
}