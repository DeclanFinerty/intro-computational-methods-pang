/// upwards-downwards interpolation

// note: this can be optimized for early stopping if correction tolerance is met.  Or not precomputing the entire table of corrections. You can do two 1D arrays for O(n) memory
// note: non uniform spacing of points doesn't matter for the right answer, as long as the path through the table is taken.  When all results are used it is the same polynomial

pub fn upward_downward(x: f64, x_points: &[f64], y_points: &[f64]) -> f64 {
    
    let n = x_points.len();
    assert_eq!(n, y_points.len());

    //this creates 'jagged' array, that shrinks in length each row. Have the y_points as the first row
    //initialize upward and downward corrections
    //upward correction, from adding upper node x_j+i to the window
    let mut dm: Vec<Vec<f64>> = vec![y_points.to_vec()];
    //downward correction from adding lower node x_j to the window
    let mut dp: Vec<Vec<f64>> = vec![y_points.to_vec()];
    


    // find the closest point to x
    let mut j0 = 0;
    let mut dx = x - x_points[0];

    for j in 1..n {
        let dx1 = x - x_points[j];
        // select the smallest |dx| value
        if dx1.abs() < dx.abs() {
            j0 = j;
            dx = dx1;
        } 
    }

    //j0 = lower end of the window for corrections, k0 is the upper end
    let mut k0 = j0;

    //evaluate rest of corrections, row i has n - i entries
    for i in 1..n {
        // add a row to compute differences, length of the vetcor - the iteration number
        let mut dm_row = vec![0.0; n - i];
        let mut dp_row = vec![0.0; n - i];
        //compute the interpolation for this new row, using previous row values and computed differences
        for j in 0..(n - i) {
            // this calculation is the same for both up and down
            let d = (dp[i - 1][j] - dm[i - 1][j + 1]) / (x_points[i + j] - x_points[j]);
            dm_row[j] = d * (x_points[j] - x);
            dp_row[j] = d * (x_points[j + i] - x);
            
        }
        dm.push(dm_row);
        dp.push(dp_row);
        
    }

    // update the interpolation with the corrections per level
    let mut f = y_points[j0];

    // dm[i][j]: correction for the window of nodes j..=j+i, formed by ADDING the node
    //           at the TOP of the window (x[j+i]) to the window j..=j+i-1
    // dp[i][j]: correction for the window of nodes j..=j+i, formed by ADDING the node
    //           at the BOTTOM of the window (x[j]) to the window j+1..=j+i

    // loop through the layers from the initial values to the linear, quadratic, cubic, etc. corrections. Alternating sides
    for i in 1..n {
        // extend the window one node: down if x is below the nearest node (dx < 0) or the top is already at the last node, otherwise up. dx flips each level so the sides alternate.
        if (dx < 0.0 || k0 == n - 1) && (j0 != 0) {
            j0 -= 1;
            // add the correction below the window values
            f += dp[i][j0];
            dx = -dx;
        }
        // if dx is positive then we are taking the upper window correction for this layer.  Also runs when j0==0, not only when dx >= 0
        // Just increment k0 because we are taking one more than the previous j0 (before subtracting).  This helps check if we are at the maximum node
        else {
            // add the correction above the window value
            f += dm[i][j0];
            dx = -dx;
            k0 += 1;
        }
    }
    
    return f;
    
}


// test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_upward_downward_5_points() {
        let x_points = vec![0.0, 0.5, 1.0, 1.5, 2.0];
        let y_points = vec![1.0, 0.938470, 0.765198, 0.511828, 0.223891];

        let result = upward_downward(0.9, &x_points, &y_points);
        assert!((result - 0.807473).abs() < 1e-6);
    }

    #[test]
    fn reproduces_quadratic_exactly() {
        // 3 points define a unique parabola, so y = x^2 must come back exact
        let xs = [0.0, 1.0, 2.0];
        let ys = [0.0, 1.0, 4.0];
        assert!((upward_downward(1.5, &xs, &ys) - 2.25).abs() < 1e-12);
    }
}