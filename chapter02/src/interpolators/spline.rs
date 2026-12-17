//! spline interpolation 
//! structure: 
//!     helper functions for run()
//!     run()
//!     helper functions for run_periodic()
//!     run_periodic


use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::Command;


fn cubic_spline(x: &Vec<f64>, f: &Vec<f64>) -> Vec<f64> {
    //! fits an cubic (m = 3) spline to the data points
    //! - p is the vector of second derivatives p", where p0=pn=0 are the fixed boundary values
    //! - d is the diagonal of the matrix A in Ap" = b, b is the b vector
    //! - The last item isn't used for c
    //! 0, 1, ..., n -> n + 1 points
    let n = x.len();

    let mut p = vec![0.0; n];
    let mut d = vec![0.0; n - 2];
    let mut b = vec![0.0; n - 2];
    let mut c = vec![0.0; n - 2];
    let mut g = vec![0.0; n - 1];
    let mut h = vec![0.0; n - 1];

    // assign the intervals and function differences
    for i in 0..n - 1 {
        h[i] = x[i + 1] - x[i];
        g[i] = f[i + 1] - f[i];
    }

    //evaluate the coefficient matrix elements
    for i in 0..n - 2 {
        d[i] = 2.0 * (h[i + 1] + h[i]);
        b[i] = 6.0 * (g[i + 1] / h[i + 1] - g[i] / h[i]);
        c[i] = h[i + 1];
    }
    let c_copy = c.clone();
    // obtain the second-order derivatives
    let z = tridiagonal_linear_eq(d, c, c_copy, b);
    for i in 1..n - 1 {
        p[i] = z[i - 1];
    }

    return p;
}

fn tridiagonal_linear_eq(d: Vec<f64>, e: Vec<f64>, c: Vec<f64>, b: Vec<f64>) -> Vec<f64> {
    //! solves a tridiagonal linear matrix of equations
    //! d is diagonal elements
    //! e and c are upper and lower off-diagonal elements.  they are the same size as d but the last item isn't used for both
    let m = b.len();

    // w is diagonal of lower matrix, v is lower off-diagonal
    // diagonal of upper is 1, t is upper off-diagonal 
    // y and z are derived from Az = LUz = Ly = b, sourced in the textbook
    let mut w = vec![0.0; m];
    let mut y = vec![0.0; m];
    let mut z = vec![0.0; m];
    let mut v = vec![0.0; m - 1];
    let mut t = vec![0.0; m - 1];

    // evaluate elements in the LU decomposition
    w[0] = d[0];
    v[0] = c[0];
    t[0] = e[0] / w[0];
    for i in 1..m - 1 {
        w[i] = d[i] - v[i - 1] * t[i - 1];
        v[i] = c[i];
        t[i] = e[i] / w[i];
    }
    w[m - 1] = d[m - 1] - v[m - 2] * t[m - 2];

    // forward substitution to obtain y
    y[0] = b[0] / w[0];
    for i in 1..m {
        y[i] = (b[i] - v[i - 1] * y[i - 1]) / w[i];
    }

    // backward substituion to obtain z
    z[m - 1] = y[m - 1];
    for i in (0..m - 1).rev() {
        z[i] = y[i] - t[i] * z[i+1];
    }

    return z;
}

fn doolittle(a: &Vec<Vec<f64>>) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let n = a.len();
    assert!(n == a[0].len(), "A is not a square matrix");
    let mut u = vec![vec![0.0; n]; n];
    let mut l = vec![vec![0.0; n]; n];

    // decomposing matrix in upper and lower triangular matrices
    for i in 0..n {
        // upper triangular
        for k in i..n {
            // summation of L(i, j) * U(j, k)
            let mut sum = 0.0;
            for j in 0..i {
                sum += l[i][j] * u[j][k];
            }

            // evaluating U(i, k)
            u[i][k] = a[i][k] - sum;
        }
        // lower triangular
        for k in i..n {
            if i == k {
                l[i][i] = 1.0;
            } else {
                // sumation of L(k, j) * U(j, i)
                let mut sum = 0.0;
                for j in 0..i {
                    sum += l[k][j] * u[j][i];
                }
                assert!(u[i][i].abs() > 1e-14, "zero pivot");
                // evaluating L(k, i)
                l[k][i] = (a[k][i] - sum) / u[i][i];
            }
        }
    }

    return (l, u)
}

fn solve_lu(a: Vec<Vec<f64>>, b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    let z = vec![0.0; n];
    let (l, u) = doolittle(&a);
    
    // solve LUz=b
    // forward substitution, Ly=b where y = Uz
    let mut y = vec![0.0; n];
    for i in 0..n {
        let mut sum = 0.0;
        // sum the Li columns (across ith row)
        for j in 0..=i {
            sum += l[i][j];
        }
        y[i] = (b[i] - sum) / l[i][i];
    }

    // back substitution

    return z;


}

fn cubic_spline_doolittle(x: &Vec<f64>, f: &Vec<f64>) -> Vec<f64> {
    //! fits an cubic (m = 3) spline to the data points
    //! - uses Doolittle factorization instead of Crout
    //! - p is the vector of second derivatives p", where p0=pn=0 are the fixed boundary values
    //! - d is the diagonal of the matrix A in Ap" = b, b is the b vector
    //! - The last item isn't used for c
    //! 0, 1, ..., n -> n + 1 points
    let n = x.len();

    let mut p = vec![0.0; n];
    let mut d = vec![0.0; n - 2];
    let mut b = vec![0.0; n - 2];
    let mut c = vec![0.0; n - 2];
    let mut g = vec![0.0; n - 1];
    let mut h = vec![0.0; n - 1];

    // assign the intervals and function differences
    for i in 0..n - 1 {
        h[i] = x[i + 1] - x[i];
        g[i] = f[i + 1] - f[i];
    }

    // matrix for the Apb equation
    let mut a = vec![vec![0.0; n]; n];
    // construct the matrix with tridiagonal elements, with the 0,nn and nn,0 values as the first and last h values respectively
    for i in 0..n {
        let prev = i - 1;
        let next =  i + 1;
        // this is the "lower" layer along the diagonal, or the upper right corner
        a[i][prev] += h[prev];
        // this is d
        a[i][i] += 2.0 * (h[prev] + h[i]);
        // this is the "upper" layer along the diagonal, or the lower left corner
        a[i][next] += h[i];
        b[i] = 6.0 * (g[i] / h[i] - g[prev] / h[prev]);

    }

    let z = solve_lu(a, b);
    for i in 1..n - 1 {
        p[i] = z[i - 1];
    }

    return p;

}

struct SplineResults {
    pub x: Vec<f64>,
    pub y : Vec<f64>,
}

fn write_csv(result: &SplineResults, suffix: &str) {
    let output_dir = PathBuf::from("data").join("spline");
    create_dir_all(&output_dir).unwrap();

    let file_path = output_dir.join(format!("spline_{}.csv", suffix));
    let file = File::create(&file_path).unwrap();
    println!("Writing to file: {:?}", file_path);

    let mut writer = BufWriter::new(file);

    writeln!(writer, "x_{},f_{}", suffix, suffix).unwrap();

    for (xi, yi) in result.x.iter().zip(result.y.iter()) {
        writeln!(writer, "{:.3},{:.3}", xi, yi).unwrap();
    }
}

/// index k of the interval [xi[k], xi[k+1]] that contains x
fn find_interval(x: f64, xi: &[f64]) -> usize {
    let mut k = 0;
    while k + 2 < xi.len() && x > xi[k + 1] {
        k += 1;
    }
    k
}

/// value of the cubic spline at x, given the nodes, values and second derivatives
fn spline_eval(x: f64, xi: &[f64], fi: &[f64], p2: &[f64]) -> f64 {
    let k = find_interval(x, xi);

    let dx = xi[k + 1] - xi[k];
    let alpha = p2[k + 1] / (6.0 * dx);
    let beta = -p2[k] / (6.0 * dx);
    let gamma = fi[k + 1] / dx - dx * p2[k + 1] / 6.0;
    let eta = dx * p2[k] / 6.0 - fi[k] / dx;

    let left = x - xi[k];
    let right = x - xi[k + 1];
    alpha * left.powi(3) + beta * right.powi(3) + gamma * left + eta * right
}

fn sin_func(x: f64) -> f64 {
    return (2.0 * x).sin() + 0.5 * (0.5 * x).sin();
}

/// evaluate the spline at m equally spaced points from xi[0] to the last node
fn sample_spline(xi: &[f64], fi: &[f64], p2: &[f64], m: usize) -> (Vec<f64>, Vec<f64>) {
    assert!(m >= 2, "need at least two sample points");
    let last = xi.len() - 1;
    let h = (xi[last] - xi[0]) / (m - 1) as f64;

    let mut x_pred = vec![0.0; m];
    let mut f_pred = vec![0.0; m];
    for i in 0..m {
        let x = xi[0] + i as f64 * h;
        x_pred[i] = x;
        f_pred[i] = spline_eval(x, xi, fi, p2);
    }
    (x_pred, f_pred)
}

pub fn run(num_steps: usize) {

    let xi = vec![-2.0, -1.76941, -0.84256, -0.29, 0.456, 1.01, 1.466, 2.33156];
    let n = xi.len() - 1;
    let m = num_steps;

    let mut x_pred = vec![0.0; m];
    let mut f_pred = vec![0.0; m];

    let mut fi = vec![0.0; n + 1];
    for i in 0..n+1 { fi[i] = sin_func(xi[i]) }

    let p2 = cubic_spline(&xi, &fi);

    // find the approximation of the function
    let (x_pred, f_pred) = sample_spline(&xi, &fi, &p2, num_steps);

    let observed = SplineResults{ x: xi, y: fi };
    write_csv(&observed, "observed");

    let interp = SplineResults{ x: x_pred, y: f_pred};
    write_csv(&interp, "interp");

    let status = Command::new("uv")
    .arg("run")
    .arg("scripts/spline.py")
    .status()
    .expect("Failed to run plotting script");

    assert!(status.success(), "Python plotting failed");

}

fn partial_pivot(A: &mut Vec<Vec<f64>>, n: usize) {
    for i in 0..n {
        // find the row (at or below i) with the largest entry in column i
        let mut pivot_row = i;
        for j in (i + 1)..n {
            if A[j][i].abs() > A[pivot_row][i].abs() {
                pivot_row = j;
            }
        }
        if pivot_row != i {
            A.swap(i, pivot_row);
        }
        assert!(A[i][i].abs() > 1e-14, "matrix is singular");
        // eliminate column i from the rows below (n is the b column)
        for j in (i + 1)..n {
            let factor = A[j][i] / A[i][i];
            // need to subtract each item in j rwo from i row, include last column b
            for k in i..=n { A[j][k] -= factor * A[i][k] };
        }
    }
}

fn back_substitue(aug: &Vec<Vec<f64>>, n: usize) -> Vec<f64> {
    let mut z = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum_val = 0.0;
        for j in (i+1)..n {
            sum_val += aug[i][j] * z[j];
        }
        z[i] = (aug[i][n] - sum_val) / aug[i][i];
    }

    return z;
}   

// solve with partial_pivot
fn solve_dense(a: Vec<Vec<f64>>, b: Vec<f64>) -> Vec<f64> {

    let nn = b.len();
    // augmented matrix: nn rows, nn + 1 columns (the last column is b)
    let mut aug = vec![vec![0.0; nn + 1]; nn];
    for i in 0..nn {
        for j in 0..nn {
            aug[i][j] = a[i][j];
        }
        aug[i][nn] = b[i];
    }

    partial_pivot(&mut aug, nn);
    let z = back_substitue(&aug, nn);

    return z;
}

fn cubic_spline_periodic(x: &Vec<f64>, f: &Vec<f64>) -> Vec<f64> {
    //! fits an cubic (m = 3) spline to the data points, for the periodic case: f0 = fn
    //! - p is the vector of second derivatives p", with the following boundary values:
    //!     - p0(x0)=p_n-1(x_n-1)
    //!     - p'0(x0) = p_n-1(x_n-1) 
    //!     - p"0(x0) = p_n-1(x_n-1)
    //! - for this periodic case we derive the a matrix and then solve with gaussian elimination directly
    //! - The last item isn't used for c
    //! 0, 1, ..., n -> n + 1 points
    //! p0 and pn are usually not used, but for periodic p0 is used
    let n = x.len();
    //intervals
    let nn = n - 1;

    assert!((f[0] - f[n - 1]).abs() < 1e-9, "function is not periodic? f0 = {:.3e} and fn-1 = {:.3e}",f[0], f[n - 1]);

    let mut p = vec![0.0; n];
    let mut b = vec![0.0; nn];
    // last one not used
    let mut g = vec![0.0; n - 1];
    let mut h = vec![0.0; n - 1];

    // matrix for the Apb equation
    let mut a = vec![vec![0.0; nn]; nn];

    // assign the intervals and function differences
    for i in 0..n - 1 {
        h[i] = x[i + 1] - x[i];
        g[i] = f[i + 1] - f[i];
    }

    // construct the matrix with tridiagonal elements, with the 0,nn and nn,0 values as the first and last h values respectively
    for i in 0..nn {
        //
        let prev = if i == 0 { nn - 1 } else {i - 1};
        let next = if i == (nn - 1) { 0 } else { i + 1 };
        // this is the "lower" layer along the diagonal, or the upper right corner
        a[i][prev] += h[prev];
        // this is d
        a[i][i] += 2.0 * (h[prev] + h[i]);
        // this is the "upper" layer along the diagonal, or the lower left corner
        a[i][next] += h[i];
        b[i] = 6.0 * (g[i] / h[i] - g[prev] / h[prev]);

    }

    // obtain the second-order derivatives
    let z = solve_dense(a, b);

    // periodic: z[0] is M0, we can apply M0 across whole range of p[i]
    for i in 0..nn {
        p[i] = z[i];
    }
    // periodic: apply first z from matrix to solve for p at the last point
    p[n - 1] = z[0];

    return p;
}


pub fn run_periodic(num_steps: usize) {

    use crate::rng::uniform::ranf;
    // could make this an argument 
    let mut seed = 42;

    let m = num_steps;

    let mut x_pred = vec![0.0; m];
    let mut f_pred = vec![0.0; m];

    let mut xi = vec![0.0; 21];
    let n = xi.len();
    let mut fi = vec![0.0; n];

    // generate 20 points along x
    for i in 0..n {
        xi[i] = ranf(&mut seed);
        fi[i] = ranf(&mut seed);
    }
    // sort f64 this way
    xi.sort_by(|a, b| a.partial_cmp(b).unwrap());
    fi[0] = fi[n - 1];

    
    let p2 = cubic_spline_periodic(&xi, &fi);

    let (x_pred, f_pred) = sample_spline(&xi, &fi, &p2, num_steps);

    let observed = SplineResults{ x: xi, y: fi };
    write_csv(&observed, "observed_periodic");

    let interp = SplineResults{ x: x_pred, y: f_pred};
    write_csv(&interp, "interp_periodic");

    let status = Command::new("uv")
    .arg("run")
    .arg("scripts/spline_periodic.py")
    .status()
    .expect("Failed to run plotting script");

    assert!(status.success(), "Python plotting failed");

}





// test
#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    fn matmul(a: &Vec<Vec<f64>>, b: &Vec<Vec<f64>>) -> Vec<Vec<f64>> {
        let n = a.len();
        let mut c = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    c[i][j] += a[i][k] * b[k][j];
                }
            }
        }
        c
    }

    fn test_matrix_4x4() -> Vec<Vec<f64>> {
        return vec![
                vec![4.0, 1.0, 2.0, 0.5],
                vec![1.0, 5.0, 1.0, 0.0],
                vec![2.0, 1.0, 6.0, 1.0],
                vec![0.5, 0.0, 1.0, 3.0],
        ]
    }

    #[test]
    fn test_tridiagonal_solver() {
        let d = vec![1.0, 2.0, 3.0];
        let e = vec![4.0, 5.0, 0.0];
        let c = vec![6.0, 7.0, 0.0];
        let b = vec![1.0, 2.0, 3.0];

        let z: Vec<f64> = vec![-7.0/101.0, 27.0/101.0, 38.0/101.0];

        let result = tridiagonal_linear_eq(d, e, c, b);
        for i in 0..result.len() {
            assert!((result[i] - z[i]).abs() < 1e-6);
        }
    }

    /// periodic tests
    /// slope of piece i (the cubic on [x_i, x_i+1]) at the point xq,
    /// built from the book's eqs (2.44)-(2.48), independent of the spline code
    fn piece_slope(x: &[f64], f: &[f64], p: &[f64], i: usize, xq: f64) -> f64 {
        let h = x[i + 1] - x[i];
        let alpha = p[i + 1] / (6.0 * h);
        let beta = -p[i] / (6.0 * h);
        let gamma = f[i + 1] / h - h * p[i + 1] / 6.0;
        let eta = h * p[i] / 6.0 - f[i] / h;
        3.0 * alpha * (xq - x[i]).powi(2) + 3.0 * beta * (xq - x[i + 1]).powi(2) + gamma + eta
    }

    /// slopes must agree at every interior node and across the wrap-around
    fn check_slope_continuity(x: &Vec<f64>, f: &Vec<f64>) {
        let n = x.len();
        let nn = n - 1;
        let p = cubic_spline_periodic(x, f);
        for i in 1..nn {
            let left = piece_slope(x, f, &p, i - 1, x[i]);
            let right = piece_slope(x, f, &p, i, x[i]);
            assert!((left - right).abs() < 1e-9, "slope jump at node {i}: {left} vs {right}");
        }
        let end = piece_slope(x, f, &p, nn - 1, x[nn]);
        let start = piece_slope(x, f, &p, 0, x[0]);
        assert!((end - start).abs() < 1e-9, "slope at the wrap: {end} vs {start}");
    }

    fn irregular_data() -> (Vec<f64>, Vec<f64>) {
        let x = vec![0.0, 0.07, 0.15, 0.31, 0.38, 0.52, 0.61, 0.70, 0.84, 0.93, 1.0];
        let f = vec![0.3, 0.8, 0.1, 0.9, 0.4, 0.6, 0.2, 0.7, 0.5, 0.95, 0.3];
        (x, f)
    }

    #[test]
    fn test_curvature_wraps_around() {
        // p_n = p_0 (the third periodic condition)
        let (x, f) = irregular_data();
        let p = cubic_spline_periodic(&x, &f);
        assert_eq!(p.len(), x.len());
        assert_eq!(p[0], p[x.len() - 1]);
    }

    #[test]
    fn test_slopes_continuous_irregular_points() {
        let (x, f) = irregular_data();
        check_slope_continuity(&x, &f);
    }

    #[test]
    fn test_slopes_continuous_few_intervals() {
        // edge cases: 2 and 3 intervals (the "previous" and "next" node coincide for 2)
        check_slope_continuity(&vec![0.0, 0.3, 1.0], &vec![1.0, 2.0, 1.0]);
        check_slope_continuity(&vec![0.0, 0.2, 0.5, 1.0], &vec![0.5, 1.5, -1.0, 0.5]);
    }

    #[test]
    fn test_matches_second_derivative_of_cosine() {
        // equally spaced samples of cos(2 pi x): p_i should be close to
        // f''(x_i) = -4 pi^2 cos(2 pi x_i); the error is about h^2/12 * f'''' = 0.32
        let n = 21;
        let x: Vec<f64> = (0..n).map(|i| i as f64 / 20.0).collect();
        let f: Vec<f64> = x.iter().map(|&xi| (2.0 * PI * xi).cos()).collect();
        let p = cubic_spline_periodic(&x, &f);
        for i in 0..n {
            let exact = -4.0 * PI * PI * (2.0 * PI * x[i]).cos();
            assert!((p[i] - exact).abs() < 0.5, "node {i}: {} vs {exact}", p[i]);
        }
        // the ends are nonzero here, unlike for a natural spline
        assert!(p[0].abs() > 30.0);
    }

    #[test]
    fn test_constant_data_has_no_curvature() {
        let x = vec![0.0, 0.1, 0.35, 0.6, 1.0];
        let f = vec![1.0; 5];
        let p = cubic_spline_periodic(&x, &f);
        for v in p {
            assert!(v.abs() < 1e-12);
        }
    }

    #[test]
    fn test_start_point_does_not_matter() {
        // a periodic spline has no special starting node: rotating the data
        // must rotate the curvatures
        let (x, f) = irregular_data();
        let nn = x.len() - 1;
        let period = x[nn] - x[0];
        let p = cubic_spline_periodic(&x, &f);
        for k in 1..nn {
            let mut x2 = Vec::new();
            let mut f2 = Vec::new();
            for j in 0..=nn {
                let idx = k + j;
                if idx <= nn {
                    x2.push(x[idx]);
                    f2.push(f[idx]);
                } else {
                    x2.push(x[idx - nn] + period);
                    f2.push(f[idx - nn]);
                }
            }
            let p2 = cubic_spline_periodic(&x2, &f2);
            for j in 0..nn {
                assert!((p2[j] - p[(k + j) % nn]).abs() < 1e-9, "start {k}, node {j}");
            }
        }
    }

    #[test]
    #[should_panic]
    fn test_non_periodic_data_panics() {
        let x = vec![0.0, 0.3, 0.6, 1.0];
        let f = vec![0.0, 1.0, 2.0, 3.0];
        cubic_spline_periodic(&x, &f);
    }

    // solver tests
    #[test]
    fn test_solve_dense_needs_a_row_swap() {
        // the first pivot is 0, so the rows must be swapped
        let z = solve_dense(vec![vec![0.0, 1.0], vec![1.0, 0.0]], vec![2.0, 3.0]);
        assert!((z[0] - 3.0).abs() < 1e-12 && (z[1] - 2.0).abs() < 1e-12);
    }

    #[test]
    fn test_solve_dense_3x3() {
        // hand-solved: x = 6, y = 15, z = -23
        let a = vec![vec![2.0, 1.0, 1.0], vec![1.0, 3.0, 2.0], vec![1.0, 0.0, 0.0]];
        let z = solve_dense(a, vec![4.0, 5.0, 6.0]);
        for (v, e) in z.iter().zip([6.0, 15.0, -23.0].iter()) {
            assert!((v - e).abs() < 1e-10, "{v} vs {e}");
        }
    }

    #[test]
    fn test_doolittle_exact() {
        let a = vec![vec![2.0, -1.0, -2.0], vec![-4.0, 6.0, 3.0], vec![-4.0, -2.0, 8.0]];
        let u = vec![vec![2.0, -1.0, -2.0], vec![0.0, 4.0, -1.0], vec![0.0, 0.0, 3.0]];
        let l = vec![vec![1.0, 0.0, 0.0], vec![-2.0, 1.0, 0.0], vec![-2.0, -1.0, 1.0]];

        let (result_l, result_u) = doolittle(&a);
        for i in 0..3 {
            for j in 0..3 {
                assert!((u[i][j] - result_u[i][j]).abs() < 1e-6, "upper doesn't match at i: {i} and j: {j}.  Here is the value: {}", result_u[i][j]);
                assert!((l[i][j] - result_l[i][j]).abs() < 1e-6, "lower doesn't match at i: {i} and j: {j}.  Here is the value: {}", result_l[i][j]);
            }
        }
    }

    #[test]
    fn test_doolittle_reconstructs_a() {
        let a = test_matrix_4x4();
        let (u, l) = doolittle(&a);
        let lu = matmul(&l, &u);
        for i in 0..4 {
            for j in 0..4 {
                assert!((lu[i][j] - a[i][j]).abs() < 1e-12, "L*U differs from A at ({i},{j})");
            }
        }
    }

    #[test]
    fn test_doolittle_triangular_shapes() {
        let (u, l) = doolittle(&test_matrix_4x4());
        for i in 0..4 {
            assert!((l[i][i] - 1.0).abs() < 1e-12, "L diagonal must be 1 at {i}");
            for j in 0..4 {
                if j > i {
                    assert!(l[i][j].abs() < 1e-12, "L not zero above diagonal at ({i},{j})");
                }
                if j < i {
                    assert!(u[i][j].abs() < 1e-12, "U not zero below diagonal at ({i},{j})");
                }
            }
        }
    }

    #[test]
    fn test_doolittle_tridiagonal_structure() {
        // tridiagonal, strictly diagonally dominant
        let n = 6;
        let mut a = vec![vec![0.0; n]; n];
        for i in 0..n {
            a[i][i] = 4.0 + 0.1 * i as f64;
            if i > 0 { a[i][i - 1] = 1.0 + 0.1 * i as f64; }
            if i + 1 < n { a[i][i + 1] = 0.5 + 0.2 * i as f64; }
        }
        let (u, l) = doolittle(&a);
        for i in 0..n {
            for j in 0..n {
                if i > j + 1 {
                    assert!(l[i][j].abs() < 1e-12, "L should be zero at ({i},{j})");
                }
                if j > i + 1 {
                    assert!(u[i][j].abs() < 1e-12, "U should be zero at ({i},{j})");
                }
            }
            if i + 1 < n {
                assert!((u[i][i + 1] - a[i][i + 1]).abs() < 1e-12, "U superdiagonal should equal A's at {i}");
            }
        }
    }

    #[test]
    fn test_solve_lu_3x3() {
        // x = [1, 2, 3] by hand: A x = [-6, 17, 16]
        let a = vec![vec![2.0, -1.0, -2.0], vec![-4.0, 6.0, 3.0], vec![-4.0, -2.0, 8.0]];
        let x = solve_lu(a, vec![-6.0, 17.0, 16.0]);
        for (v, e) in x.iter().zip([1.0, 2.0, 3.0].iter()) {
            assert!((v - e).abs() < 1e-10, "{v} vs {e}");
        }
    }

    #[test]
    fn test_doolittle_spline_matches_existing_spline() {
        let x = vec![0.0, 0.3, 0.7, 1.1, 1.8, 2.0, 2.9];
        let f = vec![0.0, 0.5, -0.2, 0.8, 0.1, -0.6, 0.4];
        let expected = cubic_spline(&x, &f);
        let got = cubic_spline_doolittle(&x, &f);
        assert_eq!(expected.len(), got.len());
        for i in 0..expected.len() {
            assert!((expected[i] - got[i]).abs() < 1e-10, "p'' differs at node {i}");
        }
    }

    #[test]
    #[should_panic]
    fn test_doolittle_zero_pivot_panics() {
        // needs the assert on u[i][i] to be added
        doolittle(&vec![vec![0.0, 1.0], vec![1.0, 0.0]]);
    }

}