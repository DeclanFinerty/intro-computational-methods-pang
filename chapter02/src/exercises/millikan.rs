/// examples concerning the millikan example



use crate::approximators::least_squares::orthogonal_polynomial_fit;
use plotters::prelude::*;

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


fn plot(direct: (f64, f64), ortho: (f64, f64)) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("plots")?;
    let root = SVGBackend::new("plots/millikan.svg", (800, 600)).into_drawing_area();
    root.fill(&WHITE)?;
    let mut chart = ChartBuilder::on(&root)
        .caption("Millikan oil-drop data", ("sans-serif", 24))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(50)
        .build_cartesian_2d(3.0f64..19.0, 0.0f64..32.0)?;
    chart.configure_mesh().x_desc("x").y_desc("charge").draw()?;

    // data points
    chart.draw_series(X.iter().zip(Y.iter()).map(|(&x, &y)| Circle::new((x, y), 4, BLUE.filled())))?;
    // direct fit: solid black line
    let line = |(s, b): (f64, f64), x: f64| (x, b + s * x);
    chart.draw_series(LineSeries::new([line(direct, 3.5), line(direct, 18.5)], &BLACK))?;
    // orthogonal-polynomial fit: dotted red (many small dots along the line)
    let dots: Vec<(f64, f64)> = (0..=75).map(|k| line(ortho, 3.5 + 0.2 * k as f64)).collect();
    chart.draw_series(dots.into_iter().map(|p| Circle::new(p, 2, RED.filled())))?;
    root.present()?;
    Ok(())
}

pub fn run() {
    // the textbook uses m = 21 (clamped to n - 1 = 14) to show that extra orders are overkill
    for m in [1, 21] {
        let (e, dq, alphas) = fit_orthogonal(m);
        println!("m = {m}: {} coefficients, charge e = {e:.5}, intercept = {dq:.5}", alphas.len());
        if alphas.len() > 2 {
            let biggest = alphas[2..].iter().fold(0.0f64, |acc, a| acc.max(a.abs()));
            println!("        largest |alpha_k| for k >= 2: {biggest:.2e}");
        }
    }
    let direct = fit_direct();
    println!("direct fit:       charge e = {:.5}, intercept = {:.5}", direct.0, direct.1);
    let ortho = { let (e, dq, _) = fit_orthogonal(1); (e, dq) };
    match plot(direct, ortho) {
        Ok(()) => println!("wrote plots/millikan.svg"),
        Err(e) => eprintln!("plot failed: {e}"),
    }
}



///claude tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_methods_give_the_same_line() {
        let (s1, b1, _) = fit_orthogonal(1);
        let (s2, b2) = fit_direct();
        assert!((s1 - s2).abs() < 1e-9, "S1: {s1} does not match S2: {s2}");
        assert!((b1 - b2).abs() < 1e-9,  "b1: {b1} does not match b2: {b2}");
    }

    #[test]
    fn higher_order_does_not_change_the_line() {
        // alpha_0 and alpha_1 are computed before any higher polynomial exists
        let (s1, b1, _) = fit_orthogonal(1);
        let (s21, b21, alphas) = fit_orthogonal(21);
        assert_eq!(alphas.len(), X.len()); // m = 21 was clamped to n - 1 = 14 -> 15 rows
        assert!((s1 - s21).abs() < 1e-12);
        assert!((b1 - b21).abs() < 1e-12);
    }
}