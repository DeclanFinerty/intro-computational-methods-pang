//! example testing the lagrange accuracy


use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::Command;

use crate::interpolators::lagrange::lagrange;

const X: [f64; 5] = [0.0, 0.4, 0.8, 1.2, 1.6];
const Y: [f64; 5] = [0.0, 0.428392, 0.742101, 0.910314, 0.970348];

fn write_xy(x: &[f64], y: &[f64]) {
    let output_dir = PathBuf::from("data").join("lagrange_example");
    create_dir_all(&output_dir).unwrap();
    let path = output_dir.join(format!("observed_xy.csv"));
    let file = File::create(&path).unwrap();
    let mut writer = BufWriter::new(file);
    writeln!(writer, "x,y").unwrap();
    for (xi, yi) in x.iter().zip(y.iter()) {
        writeln!(writer, "{},{}", xi, yi).unwrap();
    }
}

fn write_interp(x: &[f64], y_interp: &[f64], y_exact: &[f64]) {
    let output_dir = PathBuf::from("data").join("lagrange_example");
    create_dir_all(&output_dir).unwrap();
    let path = output_dir.join("interp_xy.csv");
    let file = File::create(&path).unwrap();
    let mut writer = BufWriter::new(file);
    writeln!(writer, "x,y_interp,y_exact").unwrap();
    for i in 0..x.len() {
        writeln!(writer, "{},{},{}", x[i], y_interp[i], y_exact[i]).unwrap();
    }
}

pub fn run() {
    let result_03 = lagrange(0.3, &X, &Y);
    let result_05 = lagrange(0.5, &X, &Y);

    let real_03 = 0.328627;
    let real_05 = 0.520500;

    let diff_03 = (result_03 - real_03).abs();
    let diff_05 = (result_05 - real_05).abs();

    let pct_03 = diff_03 / real_03 * 100.0;
    let pct_05 = diff_05 / real_05 * 100.0;

    println!("The results of interpolating 0.3 is this: {:.2} % difference.", pct_03);
    println!("The results of interpolating 0.5 is this: {:.2} % difference.", pct_05);

    write_xy(&X, &Y);

    // write interp
    write_interp(&[0.3, 0.5], &[result_03, result_05], &[real_03, real_05]);


    // call python plotting
    let status = Command::new("uv")
    .arg("run")
    .arg("scripts/lagrange_example.py")
    .status()
    .expect("Failed to run plotting script");

    assert!(status.success(), "Python plotting failed");
}



