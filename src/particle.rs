use std::f64::consts::PI;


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

pub fn raindrop(){
    //define gravitational acceleration
    let g = 9.8;

    let n = 1000;
    
    // define mass and drag
    let m = 1.0;
    let k = 1.0;

    let mut v = vec![0.0; n];
    let mut a = vec![0.0; n];

    v[0] = 0.0;
    a[0] = g - k * v[0]/ m;

    let dt = 0.01;


    // calculate velocity and acceleration recursively 
    for i in 1..n{

        v[i] = v[i-1] + a[i-1]*dt;
        a[i] = g - k * v[i]/ m;

        if i % 100 == 0 {
            println!("{}: {:.3} + {:.3}", i, v[i], a[i]);
        }
    }

}

