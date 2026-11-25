use std::f64::consts::PI;

pub fn particle() {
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