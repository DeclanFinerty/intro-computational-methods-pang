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



/// tests
#[cfg(test)]
mod tests {
    use super::*;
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
    

    #[test]
    fn check_exponential() {
        let mut seed = 42;
        let n = 1000000;
        let (mean, var) = get_stats(n, || rane(&mut seed));
        assert!((mean - 1.0).abs() < 5e-3, "mean was {mean}");
        assert!((var - 1.0).abs() < 2e-2, "variance was {var}");
    }


    /// gaussian
    /// #[test]
    fn check_gaussia() {

    }


}