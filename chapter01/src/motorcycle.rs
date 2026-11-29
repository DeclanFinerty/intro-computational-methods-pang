// calculate the trajectory of a motorcycle jump and maximum x distance


// define constants
const A : f64 = 0.93;
const RHO : f64 = 1.2;
const M : f64 = 250.0;
const VMAX : f64 = 60.0;
const G : f64 = 9.81;
const K : f64 = A * RHO / (2.0 * M);
// const K : f64 = 0.0;

const N : usize = 1000;
const DT : f64 = 0.1;



fn calculate_vmag(vx: f64, vy: f64) -> f64 {
    (vx*vx + vy*vy).sqrt()
}

// solve a motorcyle jump for a certain theta
fn solve_jump(theta: f64)-> f64 {

    
    let mut final_x = 0.0;

    // define initial values
    let mut x = 0.0;
    let mut y = 0.0;
    let mut prev_x;
    let mut prev_y;
    let mut vx = VMAX * theta.to_radians().cos();
    let mut vy = VMAX * theta.to_radians().sin();
    let mut vmag = calculate_vmag(vx, vy);
    // initial forces acting on the motorcycle
    let mut ax = -K * vmag * vx;
    let mut ay = -G - K * vmag * vy;

    for i in 0..N {
        prev_x = x;
        prev_y = y;
        x += vx*DT;
        y += vy*DT;
        vx += ax*DT;
        vy += ay*DT;
        vmag = calculate_vmag(vx, vy);
        // update forces
        ax = - K * vmag * vx;
        ay = -G - K * vmag * vy;

        // check if motorcycle has landed
        if i > 0 && y <= 0.0 {
            // linear interpolate x position based on when y=0
            final_x = prev_x + (x - prev_x) * (0.0 - prev_y) / (y - prev_y);
            break
        }
    }

    return final_x;
    
}

// solve for all angles 0-90
pub fn motorcycle() {

    let mut xmax = 0.0;
    let mut thetamax = 0.0;

    for theta in 0..90 {
        let x = solve_jump(theta as f64);
        if x > xmax {
            xmax = x;
            thetamax = theta as f64;
        }
    }

    println!("Maximum distance: {}", xmax);
    println!("Optimal launch angle: {}", thetamax);
}