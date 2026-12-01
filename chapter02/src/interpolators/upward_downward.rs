/// upwards-downwards interpolation


pub fn upwardDownward(x: f64, x_points: &[f64], y_points: &[f64]) -> f64 {
    let mut result = 0.0

    let n = x_points.len();

    let mut k = n - 1;

    // loop over each depth
    for i in 0..n-1 {
        k = n - 1 - i;
        let mut new_x = vec![0.0; k];
        let mut new_y = vec![0.0; k];

        new_x[0] = x_points[0];

        // loop over points in depth
        for j in 0..k {
            let yj = interp_two_points(x, &new_x[j..j+2], &new_y[j..j+2]);
            new_y[j] = yj;
            new_x[j] = x_points[j];
        }

        k -= 1;

        if k == 1 {
            result = interp_two_points(x, &new_x, &new_y);
        }

    
        return result;

    }

    
    
}


fn interp_two_points(x: f64, x_points: &[f64], y_points: &[f64]) -> f64 {
    let x0 = x_points[0];
    let x1 = x_points[1];
    let y0 = y_points[0];
    let y1 = y_points[1];

    return y0 * (x - x1) / (x0 - x1) + y1 * (x - x0) / (x1 - x0);
}



// test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upward_downward_5_points() {
        let x_points = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let y_points = vec![1.0, 0.938470, 0.765198, 0.511828, 0.223891];

        let result = upwardDownward(0.9, &x_points, &y_points);
        assert!((result - 0.807473).abs() < 1e-6);
    }

    #[test]
    fn reproduces_quadratic_exactly() {
        // 3 points define a unique parabola, so y = x^2 must come back exact
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 1.0, 4.0];
        assert!((upwardDownward(1.5, &xs, &ys) - 2.25).abs() < 1e-12);
    }
}