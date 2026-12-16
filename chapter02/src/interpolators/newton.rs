//! Newton interpolation 




// derive newton coefficients
fn newton_coeff(x_points: &[f64], y_points: &[f64]) -> Vec<f64> {
    let n: usize = x_points.len();
    assert_eq!(n, y_points.len());
    assert!(n >= 2, "need at least 2 data points!");

    let mut cj = vec![0.0; n];

    cj[0] = y_points[0];

    // initialize loop variable
    let mut cj_sum : f64;
    let mut xj_xi_prod: f64;

    // recursively solve n > 1
    for j in 1..n {
        xj_xi_prod = 1.0;
        cj_sum = 0.0;

        for k in 0..j {
            
            // compute ck sum
            cj_sum += cj[k] * xj_xi_prod;

            // compute the ck, for k 0 term
            xj_xi_prod *= x_points[j] - x_points[k];
        }
        cj[j] = (y_points[j] - cj_sum) / xj_xi_prod;
    }

    return cj;
}

// solve newton coefficients using divided differences
fn newton_coeff_divided_differences(x_points: &[f64], y_points: &[f64]) -> Vec<Vec<f64>> {
    let n: usize = x_points.len();
    assert_eq!(n, y_points.len());
    assert!(n >= 2, "need at least 2 data points!");

    let mut coeff = vec![vec![0.0; n]; n];

    for i in 0..n {
        coeff[i][0] = y_points[i];
    }

    // create upper diagonal matrix, reducing non-zero rows each column
    //loop columns
    for j in 1..n {
        // loop rows
        for i in 0..(n-j) {
            coeff[i][j] = (coeff[i + 1][j - 1] - coeff[i][j - 1]) / (x_points[i + j] - x_points[i]);
        }
    }
    return coeff;
}

/// evaluate the Newton form c0 + c1 (x-x0) + c2 (x-x0)(x-x1) + ...
/// working from the innermost bracket outwards
fn newton_eval(x: f64, x_points: &[f64], c: &[f64]) -> f64 {
    let n = c.len();
    let mut result = c[n - 1];
    for k in (0..n - 1).rev() {
        result = result * (x - x_points[k]) + c[k];
    }
    result
}


fn newton_roots_approx(x_points: &[f64], y_points: &[f64]) -> f64 {
    let table = newton_coeff_divided_differences(y_points, x_points);
    let root = newton_eval(0.0, y_points, &table[0][..]);
    return root;
}




/// claude tests
#[cfg(test)]
mod tests {

use super::*;
    // only use for test
    use crate::interpolators::lagrange::lagrange;

    // erf table from the book (exercise 2.2)
    const X: [f64; 5] = [0.0, 0.4, 0.8, 1.2, 1.6];
    const Y: [f64; 5] = [0.0, 0.428392, 0.742101, 0.910314, 0.970348];

    #[test]
    fn test_two_points_is_a_line() {
        // c0 = y0, c1 = slope
        let c = newton_coeff(&[1.0, 3.0], &[2.0, 8.0]);
        assert_eq!(c.len(), 2);
        assert!((c[0] - 2.0).abs() < 1e-12);
        assert!((c[1] - 3.0).abs() < 1e-12);
    }

    #[test]
    fn test_hand_computed_coefficients() {
        // data from x^2 + x + 1 at x = 0, 1, 2
        // c0 = 1, c1 = (3 - 1)/1 = 2, c2 = (7 - (1 + 2*2)) / (2*1) = 1
        let c = newton_coeff(&[0.0, 1.0, 2.0], &[1.0, 3.0, 7.0]);
        let expected = [1.0, 2.0, 1.0];
        for i in 0..3 {
            assert!((c[i] - expected[i]).abs() < 1e-12, "c[{i}] = {}", c[i]);
        }
    }

    #[test]
    fn test_reproduces_the_data_points() {
        // the interpolating polynomial must pass through every data point
        let c = newton_coeff(&X, &Y);
        for i in 0..X.len() {
            let value = newton_eval(X[i], &X, &c);
            assert!((value - Y[i]).abs() < 1e-12, "node {i}: {value} vs {}", Y[i]);
        }
    }

    #[test]
    fn test_reproduces_irregularly_spaced_data() {
        let x = [-1.0, 0.0, 0.5, 2.0, 3.5, 4.0];
        let y = [3.0, -1.0, 2.5, 0.0, 7.0, -2.0];
        let c = newton_coeff(&x, &y);
        for i in 0..x.len() {
            assert!((newton_eval(x[i], &x, &c) - y[i]).abs() < 1e-9);
        }
    }

    #[test]
    fn test_exact_for_a_cubic() {
        // a degree-3 polynomial sampled at 5 points: c3 is the leading
        // coefficient and everything above it is zero
        let f = |x: f64| 2.0 * x.powi(3) - x * x + 3.0 * x - 5.0;
        let x = [-1.0, 0.0, 0.5, 2.0, 3.5];
        let y = [f(x[0]), f(x[1]), f(x[2]), f(x[3]), f(x[4])];
        let c = newton_coeff(&x, &y);
        assert!((c[3] - 2.0).abs() < 1e-9, "c3 = {}", c[3]);
        assert!(c[4].abs() < 1e-9, "c4 = {}", c[4]);
    }

    #[test]
    fn test_agrees_with_lagrange_between_nodes() {
        // both methods build the same unique polynomial
        let c = newton_coeff(&X, &Y);
        for &x in &[0.3, 0.5, 1.0, 1.4] {
            let newton = newton_eval(x, &X, &c);
            let lag = lagrange(x, &X, &Y);
            assert!((newton - lag).abs() < 1e-10, "x = {x}: {newton} vs {lag}");
        }
    }

    #[test]
    fn test_node_order_changes_coefficients_not_polynomial() {
        let x_rev = [1.6, 1.2, 0.8, 0.4, 0.0];
        let y_rev = [0.970348, 0.910314, 0.742101, 0.428392, 0.0];
        let c = newton_coeff(&X, &Y);
        let c_rev = newton_coeff(&x_rev, &y_rev);
        assert!((c[1] - c_rev[1]).abs() > 1e-3);   // coefficients differ
        let a = newton_eval(0.3, &X, &c);
        let b = newton_eval(0.3, &x_rev, &c_rev);
        assert!((a - b).abs() < 1e-10);            // same polynomial
    }

    #[test]
    #[should_panic]
    fn test_one_point_panics() {
        newton_coeff(&[1.0], &[2.0]);
    }

    #[test]
    #[should_panic]
    fn test_length_mismatch_panics() {
        newton_coeff(&[1.0, 2.0, 3.0], &[1.0, 2.0]);
    }

    // non-claude test
    #[test]
    fn test_newton_divdiff_5_points() {
        let x_points = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let y_points = vec![1.0, 0.938470, 0.765198, 0.511828, 0.223891];

        let c = newton_coeff_divided_differences(&x_points, &y_points);

        let result = newton_eval(0.9, &x_points, &c[0][..]);
        // this uses the expected interpolated value, not the actual bessel value of J_0(0.9) = 0.807524
        assert!((result - 0.807473).abs() < 1e-6, "result was {result}");
    }

    #[test]
    fn test_divdiff_hand_computed() {
        // data from x^2 + x + 1: first row of the table should be [1, 2, 1]
        let c = newton_coeff_divided_differences(&[0.0, 1.0, 2.0], &[1.0, 3.0, 7.0]);
        let expected = [1.0, 2.0, 1.0];
        for j in 0..3 {
            assert!((c[0][j] - expected[j]).abs() < 1e-12, "c[0][{j}] = {}", c[0][j]);
        }
    }

    #[test]
    fn test_divdiff_matches_newton_coeff() {
        // two different routes to the same coefficients
        let x_points = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let y_points = vec![1.0, 0.938470, 0.765198, 0.511828, 0.223891];
        let table = newton_coeff_divided_differences(&x_points, &y_points);
        let direct = newton_coeff(&x_points, &y_points);
        for j in 0..5 {
            assert!((table[0][j] - direct[j]).abs() < 1e-10, "j = {j}");
        }
    }

    #[test]
    fn test_newton_approx_root() {
        let mut x_points = vec![0.0;11];
        let mut y_points = vec![0.0;11];
        let mut x_val;
        for i in 0..11 {
            x_val = 1.0 + 0.1*i as f64;
            x_points[i] = x_val;
            y_points[i] = x_val.exp() * x_val.ln() - x_val * x_val;
        }
        let root = newton_roots_approx(&x_points, &y_points);
        // true root
        assert!((root - 1.6946009).abs() < 1e-4, "x = {root}");
        // expected
        assert!((root - 1.6946327480).abs() < 1e-9, "x = {root}");
    }
}