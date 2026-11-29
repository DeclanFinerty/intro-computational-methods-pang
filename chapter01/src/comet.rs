// Comet simulation

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::fs::create_dir_all;
use indicatif;

// Assume sun is at the origin
// m in an AU
const AU : f64 = 1.496e11;
const DAYS : f64 = 86400.0;  // seconds in a day
// gravitational constant
const G : f64 = 6.67430e-11 * (DAYS * DAYS) / (AU * AU * AU);  
// sun mass
const M : f64 = 1.989e30;  // sun mass in kg
//aphelion distance in AU
const R_A : f64 = 5.28e12 / AU;
// aphelion velocity in AU/day
const V_A : f64 = 9.12e2 * DAYS / AU;

// number of days
const T : f64 = 75000.0;


fn calculate_r(x: f64, y: f64) -> f64 {
    (x.powi(2) + y.powi(2)).sqrt()
}

fn calculate_acceleration(x: f64, y: f64) -> (f64, f64) {
    let r = calculate_r(x, y);
    let axi = -G * M * x / r.powi(3);
    let ayi = -G * M * y / r.powi(3);
    return (axi, ayi);
}

pub fn comet(dt: f64) {

    let n = (T / dt) as usize;

    println!("G = {}", G);
    println!("GM = {}", G * M);
    // 
    let mut ax = vec![0.0; n];
    let mut ay = vec![0.0; n];
    let mut vx = vec![0.0; n];
    let mut vy = vec![0.0; n];
    let mut x = vec![0.0; n];
    let mut y = vec![0.0; n];

    // set initial position and velocity
    x[0] = R_A;   // initial x position in AU
    vy[0] = V_A;  // initial y velocity in AU/day
    println!("Initial position: x = {}, y = {}", x[0], y[0]);
    println!("Initial velocity: vx = {}, vy = {}", vx[0], vy[0]);

    let (axi, ayi) = calculate_acceleration(x[0], y[0]);
    ax[0] = axi;
    ay[0] = ayi;
    println!("Initial acceleration: ax = {}, ay = {}", ax[0], ay[0]);

    let pb = indicatif::ProgressBar::new((n / 1000) as u64);

    for i in 0..n-1 {
        // update position and velocity using simple Euler method
        x[i+1] = x[i] + vx[i] * dt;
        y[i+1] = y[i] + vy[i] * dt;

        let (axi, ayi) = calculate_acceleration(x[i], y[i]);
        ax[i] = axi;
        ay[i] = ayi;
        vx[i+1] = vx[i] + ax[i] * dt;
        vy[i+1] = vy[i] + ay[i] * dt;
        if i % 1000 == 0 {
            pb.inc(1);
        }
        
    }
    pb.finish_with_message("Simulation complete");

    write_to_file(&x, &y, &vx, &vy, &ax, &ay, &format!("comet_trajectory_{}.csv", dt));
}


fn write_to_file(x: &Vec<f64>, y: &Vec<f64>, vx: &Vec<f64>, vy: &Vec<f64>, ax: &Vec<f64>, ay: &Vec<f64>, filename: &str) {
    

    let output_dir = PathBuf::from("data").join("comet");
    create_dir_all(&output_dir).unwrap();

    let file_path = output_dir.join(filename);
    let file = File::create(&file_path).unwrap();
    println!("Writing to file: {:?}", file_path);

    let mut writer = BufWriter::new(file);

    writeln!(writer, "x,y,vx,vy,ax,ay").unwrap();
    // write every kth step
    let k = 7500; // write every 7500th step
    for i in (0..x.len()).step_by(k) {
        writeln!(writer, "{},{},{},{},{},{}", x[i], y[i], vx[i], vy[i], ax[i], ay[i]).unwrap();
    }
}


pub fn run_dt_analysis() {

    let dt_vals = vec![0.001, 0.002, 0.005, 0.01, 0.02];

    for &dt in dt_vals.iter() {
        comet(dt);
        // Here you would calculate the energy for this dt and store it in energies[i]
    }
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_r() {
        let r = calculate_r(3.0, 4.0);
        assert_eq!(r, 5.0);
    }

    #[test]
    fn test_acceleration_points_to_origin() {
        let (ax, ay) = calculate_acceleration(10.0, 0.0);

        assert!(ax < 0.0);
        assert_eq!(ay, 0.0);
    }

    #[test]
    fn test_acceleration_third_quadrant() {
        let (ax, ay) = calculate_acceleration(-10.0, -10.0);

        assert!(ax > 0.0);
        assert!(ay > 0.0);
    }
}   