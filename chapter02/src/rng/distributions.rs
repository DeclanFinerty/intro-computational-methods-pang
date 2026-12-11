/// generating distributions using random numbers


use super::uniform::ranf;
use std::f64::consts::PI;

/// generate an exponential random number from a uniform random numebr in [0,1]
fn rane(seed: &mut i32) -> f64 {
    return -(1.0 - ranf(seed)).ln();
}

/// generate 2 gaussian random numbers from two uniform random number in [0,1]
fn rang(seed: &mut i32) -> (f64, f64) {
    let rho = (2.0 * rane(seed)).sqrt();
    let phi = 2.0 * PI * ranf(seed);
    (rho * phi.cos(), rho * phi.sin())
}

/// helper to compute stats
fn get_stats(n: usize, mut draw: impl FnMut() -> f64) -> (f64, f64) {
    let (mut s, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let x = draw();
        s += x;
        s2 += x * x;
    }
    let mean = s / n as f64;
    // if expanding variance (xi - x_bar)^2 / n, sum_i 2 xi x_bar term is just 2 x_bar^2, allows one loop
    (mean, s2 / n as f64 - mean * mean)
}

fn compute_gaussian_correlation(n: usize, seed: &mut i32) -> f64 {
    let (mut sum_x, mut sum_y) = (0.0, 0.0);
    let mut sum_xy = 0.0;
    let (mut sum_xx, mut sum_yy) = (0.0, 0.0);
    for _ in 0..n {
        let (x, y) = rang(seed);
        sum_x += x;
        sum_y += y;
        sum_xy += x * y;
        sum_xx += x * x;
        sum_yy += y * y;
    }
    let x_bar = sum_x / n as f64;
    let y_bar = sum_y / n as f64;
    let x_var = sum_xx / n as f64 - x_bar * x_bar;
    let y_var = sum_yy / n as f64 - y_bar * y_bar;

    return (sum_xy / n as f64 - x_bar*y_bar) / (x_var.sqrt() * y_var.sqrt());

}

/// tests
#[cfg(test)]
mod tests {
    use super::*;
    
    
    #[test]
    fn test_exponential() {
        let mut seed = 42;
        let n = 1_000_000;
        let (mean, var) = get_stats(n, || rane(&mut seed));
        assert!((mean - 1.0).abs() < 5e-3, "mean was {mean}");
        assert!((var - 1.0).abs() < 2e-2, "variance was {var}");
    }

    #[test]
    fn test_gaussian() {
        let mut seed = 42;
        let n = 1000000;
        let (mean, var) = get_stats(n, || rang(&mut seed).0);
        assert!((mean - 0.0).abs() < 5e-3, "mean was {mean}");
        assert!((var - 1.0).abs() < 1e-2, "variance was {var}");
    }

    #[test]
    fn test_gaussian_correlation() {
        let mut seed = 42;
        let n: usize = 1_000_000;
        let corr = compute_gaussian_correlation(n, &mut seed);
        assert!((corr - 0.0).abs() < 5e-3, "correlation was {corr}");
    }


}