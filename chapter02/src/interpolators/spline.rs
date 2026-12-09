/// spline interpolation 


use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::Command;


fn cubic_spline(x: &Vec<f64>, f: &Vec<f64>) -> Vec<f64> {
    // fits an cubic (m = 3) spline to the data points
    // p is the vector of second derivatives p", where p0=pn=0 are the fixed boundary values
    // d is the diagonal of the matrix A in Ap" = b, b is the b vector
    // The last item isn't used for c
    // 0, 1, ..., n -> n + 1 points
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
    // solves a tridiagonal linear matrix of equations
    // d is diagonal elements
    // e and c are upper and lower off-diagonal elements.  they are the same size as d but the last item isn't used for both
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

fn sin_func(x: f64) -> f64 {
    return (2.0 * x).sin() + 0.5 * (0.5 * x).sin();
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
    let h = (xi[n] - xi[0]) / (m as f64);
    let mut x = xi[0];
    x_pred[0] = x;
    f_pred[0] = sin_func(x);
    for i in 1..m {
        x += h;
        x_pred[i] = x;

        // find the interval where x resides
        let mut k = 0;
        let mut dx = x - xi[0];
        while dx > 0.0 {
            k += 1;
            dx = x - xi[k];
        }
        k -= 1;

        // find the value of function f(x)
        dx = xi[k + 1] - xi[k];
        let alpha = p2[k + 1] / (6.0 * dx);
        let beta = -p2[k] / (6.0 * dx);
        let gamma = fi[k + 1] / dx - dx * p2[k + 1] / 6.0;
        let eta = dx * p2[k] / 6.0 - fi[k] / dx;
        let f = alpha * (x - xi[k]) * (x - xi[k]) * (x - xi[k]) 
        + beta * (x - xi[k + 1]) * (x - xi[k + 1]) * (x - xi[k + 1])
        + gamma * (x - xi[k]) + eta * (x - xi[k + 1]);

        f_pred[i] = f;

    }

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





// test
#[cfg(test)]
mod tests {
    use super::*;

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


    
}