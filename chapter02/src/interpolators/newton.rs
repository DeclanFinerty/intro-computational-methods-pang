//! Newton interpolation scheme


// derive newton coefficients



// newton interpolation
pub fn newton(x: f64, x_points: &[f64], y_points: &[f64]) -> f64 {
    let mut result = 0.0;
    let n: usize = x_points.len();
    assert_eq!(n, y_points.len());
    assert!(n >= 2, "need at least 2 data points!");

    let mut cj = y_points[0];
    let mut x_xi = 1.0;
    let mut xj_xi_num = 1.0;
    let mut xj_xi_denom = 1.0;

    // handle if n == 1

    // handle if n == 2

    // recursively solve higher n
    for j in 1..n {
        result += cj * x_xi;

        cj = (y_points[j] - (cj * xj_xi_num)) / xj_xi_denom;

        x_xi *= (x - x_points[j - 1]);
        xj_xi_num *= ();
        xj_xi_denom *= ();
        
        
    }
    return result;
}


