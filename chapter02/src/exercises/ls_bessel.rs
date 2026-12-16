//! example of least squares with bessel function

use crate::approximators::least_squares::orthogonal_polynomial_fit;


const X: [f64; 13] = [-1.0, -0.9, -0.8, -0.6, -0.4, -0.2, 0.0, 0.2, 0.4, 0.6, 0.8, 0.9, 1.0];
const Y: [f64; 13] = [-0.260052, -0.142449, 0.002508, 0.339986, 0.671133, 0.912005, 1.0, 0.912005, 0.671133, 0.339986, 0.002508, -0.142449, -0.260052];

// least squares approach from textbook
fn fit_orthogonal(m: usize) -> (Vec<f64>, Vec<Vec<f64>>) {

    let u = orthogonal_polynomial_fit(m, &X, &Y);
    // get order (number of rows) , m + 1 orders
    let rows = u.len();
    // get number of points (number of columns) , n + 1 points
    let columns = u[0].len();
    
    let mut coeffs = vec![0.0; rows];

    for i in 0..rows {
        coeffs[i] = u[i][columns - 1];
    }
    return (coeffs, u);
}

fn bessel_approx(x: f64) -> f64 {
    1.0 - 2.2499997*x.powi(2) + 1.2656208*x.powi(4) - 0.3163866*x.powi(6) + 0.0444479*x.powi(8) - 0.0039444*x.powi(10) + 0.0002100*x.powi(12)
}

pub fn run() {
    // the textbook uses m = 21 (clamped to n - 1 = 14) to show that extra orders are overkill
    let mut result: Vec<f64>;
    let m_list = vec![2, 4, 6, 8, 10, 12, 14];
    let mut diffs: Vec<f64> = vec![0.0; m_list.len()];

    let mut point_error: f64;
    let mut approx_error: f64 = 0.0;

    // compute approximation error
    for i in 0..X.len() {
        approx_error = approx_error.max((bessel_approx(X[i])- Y[i]).abs());
    }

    println!("The approximation maximum error is {:.3e}", approx_error);

    for idx in 0..m_list.len() {
        let m = m_list[idx];
        let (coeffs, u) = fit_orthogonal(m);
        let k_len = coeffs.len();
        let num_points = u[0].len() - 1;
        result = vec![0.0; num_points];
        assert_eq!(num_points, Y.len(), "there are {} number of points in Y, only {} in u", Y.len(), num_points);

        // loop ove the number of points (columns)
        for i in 0..num_points {
            // loop over the k orders
            for k in 0..k_len {
                result[i] += u[k][num_points] * u[k][i];
            }
        }
        
        // compute differences between expected values
        for i in 0..num_points {
            point_error = (result[i] - Y[i]).abs();
            diffs[idx] = diffs[idx].max(point_error);
        }

        println!("m = {m}: rows = {k_len}, max fit error = {:.3e}", diffs[idx]);

    }
}