use std::f64::consts::PI;
use std::fs::File;
use std::io::{BufWriter, Write};

pub fn particle_one_d() {
    let n = 100000;
    let j = 500.0;

    let mut x = vec![0.0; n];
    let mut v = vec![0.0; n];

    // Assign time step and initial position and velocity
    let dt = 2.0*PI/n as f64;
    x[0] = 0.0;
    v[0] = 1.0;

    //Calculate other position and velocity recursively
    //output the result in every j timesteps
    for i in 1..n {
        
        x[i] = x[i-1] + v[i-1]*dt;
        v[i] = v[i-1] - x[i-1]*dt;

        if i % j as usize == 0 {
            let t = i as f64 * dt;
            println!("{}: {:.3} + {:.3} + {:.3}", i, t, x[i], v[i]);
        }
        
    }

}

// define constants
const G: f64 = 9.81; // gravitational acceleration
const N: usize = 10000; // number of timesteps

struct SimulationResult {
    pub ratio: f64,
    pub height : Vec<f64>,
    pub velocity: Vec<f64>,
    pub terminal_velocity: f64,
}

fn simulate_raindrop(ratio: f64, freefall: bool) -> SimulationResult {
    
    let mut h = vec![0.0; N];
    let mut v = vec![0.0; N];
    let mut a = G;
    let dt = 0.01;

    // define starting constants
    h[0] = 100.0; // initial height
    v[0] = 0.0;

    // calculate velocity and acceleration recursively 
    for j in 1..N{

        v[j] = v[j-1] + a*dt;
        h[j] = h[j-1] - v[j-1]*dt;
        if freefall {
            a = G;
        } else {
            // mk is the mass to drag ratio, dividing is k/m
            a = G - v[j] / ratio;
            
        }

        if j % 200 == 0 {
            println!("{}: h: {:.3}\tv: {:.3}\ta: {:.3}, kvm: {:.3}", j, h[j], v[j], a, v[j]/ratio);
        }        
        if h[j] <= 0.0 {
            println!("Ground hit! at step {}, h: {:.3}", j, h[j]);
            break;
        }
    }

    // check if last two values are the same
    if {v[N-1] - v[N-2]}.abs() < 1e-6 {
        println!("Terminal velocity reached: {:.3}", v[N-1]);
    }
    else {
        println!("Terminal velocity not reached, last velocity: {:.3}", v[N-1]);
    }
    let terminal_velocity = v[N-1];

    SimulationResult {
        ratio,
        height: h,
        velocity: v,
        terminal_velocity: terminal_velocity,
    }
}

fn write_hv_csv(result: SimulationResult) {
    let file = File::create(format!("raindrop_{}.csv", result.ratio)).unwrap();

    let mut writer = BufWriter::new(file);

    writeln!(writer, "height,velocity").unwrap();

    for (h, v) in result.height.iter().zip(result.velocity.iter()) {
        writeln!(writer, "{:.3},{:.3}", h, v).unwrap();
    }
}

fn write_tv_csv(terminal_velocities: Vec<f64>, mk: Vec<f64>) {
    let file = File::create("terminal_velocities.csv").unwrap();
    let mut writer = BufWriter::new(file);

    writeln!(writer, "ratio,terminal_velocity").unwrap();

    for (ratio, tv) in mk.iter().zip(terminal_velocities.iter()) {
        writeln!(writer, "{:.3},{:.3}", ratio, tv).unwrap();
    }
}

pub fn raindrop(freefall: bool){
    // define mass and drag ratios
    let mk = vec![0.1, 0.5, 1.0, 2.0, 5.0];
    let mut terminal_velocities = vec![0.0; mk.len()];

    for (i, ratio) in mk.iter().enumerate() {
        let result = simulate_raindrop(*ratio, freefall);
        terminal_velocities[i] = result.terminal_velocity;
        write_hv_csv(result);
    }
    write_tv_csv(terminal_velocities, mk);
}


