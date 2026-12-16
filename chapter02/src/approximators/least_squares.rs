//! least squares approximator


pub fn orthogonal_polynomial_fit(m: usize, x: &[f64], f: &[f64]) -> Vec<Vec<f64>> {
    //! u array: each row is an order, each column is a point.  Each row is basically an orthogonal basis vector.  
    //! - the last column is ak, the coefficient for each order.  
    //! - m + 1 rows, n + 1 columns

    let n: usize = x.len();
    assert_eq!(n, f.len());
    assert!(n >= 2, "need at least 2 data points!");

    // check order of the curve
    let m = if m > n - 1 {
        n - 1 
    } else {
        m
    };

    // m + 1 rows, n + 1 columns
    let mut u: Vec<Vec<f64>> = vec![vec![0.0; n + 1]; m + 1];
    let mut s = vec![0.0; n];
    let mut g = vec![0.0; n];
    let mut h = vec![0.0; n];

    // zeroth-order polynomial
    // u0 is all 1.0
    for i in 0..n {
        u[0][i] = 1.0;
        let stmp = u[0][i] * u[0][i];
        s[0] += stmp;
        g[0] += x[i] * stmp;
        u[0][n] += u[0][i] * f[i];
    }
    g[0] = g[0] / s[0];
    u[0][n] = u[0][n] / s[0];

    if m == 0 { return u;}

    // first-order polynomial
    for i in 0..n {
        u[1][i] = x[i] * u[0][i] - g[0] * u[0][i];
        s[1] += u[1][i] * u[1][i];
        g[1] += x[i] * u[1][i] * u[1][i];
        h[1] += x[i] * u[1][i] * u[0][i];
        u[1][n] += u[1][i] * f[i];
    }
    g[1] = g[1] / s[1];
    h[1] = h[1] / s[0];
    u[1][n] = u[1][n] / s[1];

    // obtain highest order polynomials recursively
    if m >= 2 {
        for i in 1..m {
            // over j points
            for j in 0..n {
                u[i + 1][j] = x[j] * u[i][j] - g[i] * u[i][j] - h[i] * u[i - 1][j];
                // compute magnitude of uk for normalization
                s[i + 1] += u[i + 1][j] * u[i + 1][j];
                // compute dot products
                g[i + 1] += x[j] * u[i + 1][j] * u[i + 1][j];
                h[i + 1] += x[j] * u[i + 1][j] * u[i][j];
                u[i + 1][n] += u[i + 1][j] * f[j];
            }
            // run back through the g and h by the magnitude of the uk
            g[i + 1] = g[i + 1] / s[i + 1];
            h[i + 1] = h[i + 1] / s[i];
            u[i + 1][n] = u[i + 1][n] / s[i + 1];
        }
    }
    return u;
}


//tests
// we need tests to check that the function recovers the proper function
// need tests to check that the coefficients u are orthogonal
#[cfg(test)]
mod tests {
    use super::*;

    const X: [f64; 8] = [0.0, 0.7, 1.1, 2.0, 2.4, 3.5, 4.1, 5.0]; // uneven spacing
    const F: [f64; 8] = [1.2, 0.3, 2.9, 1.1, 4.0, 2.2, 5.1, 3.3]; // arbitrary "noisy

    // fitted value at data point i: sum of k over alpha_k * u_k(x_i)
    fn fitted(u: &[Vec<f64>], i: usize, n: usize) -> f64 {
        u.iter().map(|row| row[n] * row[i]).sum()
    }
    fn dot(a: &[f64], b: &[f64]) -> f64 {
        a.iter().zip(b).map(|(p, q)| p * q).sum()
    }

    #[test]
    fn recovers_exact_cubic() {
        let f: Vec<f64> = X.iter().map(|&x| 1.0 - 2.0 * x + 0.5 * x * x + 0.1 * x.powi(3)).collect();
        let u = orthogonal_polynomial_fit(3, &X, &f);
        for i in 0..X.len() {
            assert!((fitted(&u, i, X.len()) - f[i]).abs() < 1e-9);
        }
    }

    #[test]
    fn basis_is_orthogonal() {
        let n = X.len();
        let u = orthogonal_polynomial_fit(4, &X, &F);
        // loop through u basis vectors and compare them, dot products should be 0
        for j in 0..u.len() {
            for k in (j + 1)..u.len() {
                let scale = (dot(&u[j][..n], &u[j][..n]) * dot(&u[k][..n], &u[k][..n])).sqrt();
                assert!(dot(&u[j][..n], &u[k][..n]).abs() < 1e-9 * scale);
            }
        }
    }

    #[test]
    fn residual_is_orthogonal_to_every_basis_function() {
        // this is the least-squares condition itself (the normal equations)
        // tests that the (fitted points - fi) * uj = 0
        let n = X.len();
        let u = orthogonal_polynomial_fit(3, &X, &F);
        let resid: Vec<f64> = (0..n).map(|i| F[i] - fitted(&u, i, n)).collect();
        for row in &u {
            assert!(dot(&resid, &row[..n]).abs() < 1e-9);
        }
    }

    #[test]
    fn m1_matches_closed_form_regression_line() {
        let n = X.len() as f64;
        let (sx, sy): (f64, f64) = (X.iter().sum(), F.iter().sum());
        let sxy = dot(&X, &F);
        let sxx = dot(&X, &X);
        let slope = (n * sxy - sx * sy) / (n * sxx - sx * sx);
        let icpt = (sy - slope * sx) / n;
        let u = orthogonal_polynomial_fit(1, &X, &F);
        for i in 0..X.len() {
            assert!((fitted(&u, i, X.len()) - (icpt + slope * X[i])).abs() < 1e-9);
        }
    }

    #[test]
    fn too_high_order_is_clamped_to_n_minus_1() {
        let u = orthogonal_polynomial_fit(20, &X, &F);
        assert_eq!(u.len(), X.len());               // rows 0..=n-1
        for i in 0..X.len() {                        // degree n-1 interpolates exactly
            assert!((fitted(&u, i, X.len()) - F[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn m0_is_the_mean() {
        let u = orthogonal_polynomial_fit(0, &X, &F);
        let mean = F.iter().sum::<f64>() / F.len() as f64;
        assert!((u[0][X.len()] - mean).abs() < 1e-12);
    }


}