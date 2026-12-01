/// Computes the lagrangian interpolation from the given data points
/// This doesn't cover cases where there are many many data pointsS



pub fn lagrange(x: f64, x_points: &[f64], y_points: &[f64]) -> f64 {
    let mut result = 0.0;

    // Loop over each point
    for (i, &xi) in x_points.iter().enumerate() {
        let mut term = y_points[i];
        for (j, &xj) in x_points.iter().enumerate() {
            if i != j {
                term *= (x - xj) / (xi - xj);
            }
        }
        result += term;
    }
    return result;
}


// test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lagrange_5_points() {
        let x_points = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let y_points = vec![1.0, 0.938470, 0.765198, 0.511828, 0.223891];

        let result = lagrange(0.9, &x_points, &y_points);
        assert!((result - 0.807473).abs() < 1e-6);
    }

    #[test]
    fn reproduces_quadratic_exactly() {
        // 3 points define a unique parabola, so y = x^2 must come back exact
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 1.0, 4.0];
        assert!((lagrange(1.5, &xs, &ys) - 2.25).abs() < 1e-12);
    }
}