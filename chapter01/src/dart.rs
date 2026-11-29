// calculate pi by throwing darts at a square with an inscribed circle

use rand::random_range;
const N: usize = 1000000; 

pub fn darts() {

    let mut inside_circle = 0;
    let mut outside_circle = 0;

    for _ in 0..N {
        // "throw" the dart
        let x: f64 = random_range(-1.0..1.0);
        let y: f64 = random_range(-1.0..1.0);

        // check if the dart is inside the circle
        if x*x + y*y <= 1.0 {
            inside_circle += 1;
        } else {
            outside_circle += 1;
        }
    }
    println!("Inside circle: {}", inside_circle);
    println!("Outside circle: {}", outside_circle);

    // estimate pi using the points inside
    //probabilty of a dart landing inside the circle is pi/4
    let pi = 4.0 * (inside_circle as f64) / (N as f64);

    println!("Estimated pi: {}", pi);
    

}
