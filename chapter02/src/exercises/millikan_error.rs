//! find the millikan error 

use crate::approximators::least_squares::orthogonal_polynomial_fit;


const X: [f64; 15] = [4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0];
const Y: [f64; 15] = [6.558, 8.206, 9.880, 11.50, 13.14, 
14.81, 16.40, 18.04, 19.68, 21.32, 
22.96, 24.60, 26.24, 27.88, 29.52];


// least squares approach from textbook
fn fit_orthogonal(m: usize) -> (f64, f64, Vec<f64>) {
    let n = X.len();

    let u = orthogonal_polynomial_fit(m, &X, &Y);

    let mean_x = X.iter().sum::<f64>() / n as f64;
    let alphas: Vec<f64> = u.iter().map(|row| row[n]).collect();

    return (alphas[1], alphas[0] - alphas[1] * mean_x, alphas)
}

// example of directly fittig to p1(x) = a0+a1*x
fn fit_direct() -> (f64, f64) {
    let n = X.len() as f64;

    let mut c1 = 0.0;
    let mut c2 = 0.0;
    let mut c3 = 0.0;
    let mut c4 = 0.0;

    for i in 0..X.len() {
        c1 += X[i];
        c2 += X[i] * X[i];
        c3 += Y[i];
        c4 += X[i] * Y[i];
    }
    let g = c1 * c1 - n * c2;
    // returns estimated error (a0) and fundamental charge (a1)
    let a0 = (c1 * c4 - c2*c3) / g;
    let a1 = (c1 * c3 - n * c4) / g;

    return (a1, a0)

}


pub fn run() {
    
    let n = X.len();

    let mut sigma: f64;
    let mut fi: f64;
    let mut sum = 0.0;

    let direct = fit_direct();
    
    println!("direct fit:       charge e = {:.5}, intercept = {:.5}", direct.0, direct.1);

    for i in 0..n {
        sigma = Y[i] * 0.05;
        fi = X[i] * direct.0 + direct.1;
        sum += ((Y[i] - fi).abs().powi(2)) / (sigma * sigma);
    }

    let chi_sq = (1.0 / (n as f64)) * sum;

    println!("The Chi-squared is {:.3e}", chi_sq);

}