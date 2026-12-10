/// uniform random number generators
/// randf is the main one because the pow(2,63) - 1 is not prime, and has a different period.  Bigger modulus isn't better

use std::fs::{File, create_dir_all};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::Command;

/// generate a uniform random number in [0,1]
/// following x(i+1) = a * x(i) mod c with a = pow(7,5) and
/// c = pow(2,31) - 1.
pub fn ranf(seed: &mut i32) -> f64 {
    const A: i32 = 16807;
    const C: i32 = 2147483647;
    const Q: i32 = 127773;
    const R: i32 = 2836;

    assert!(0 < *seed);
    assert!(*seed < C);

    let h = *seed / Q;
    let l = *seed % Q;
    let t = A * l - R * h;
    if t> 0 {
        *seed = t;
    } else {
        *seed = C + t;
    }
    return *seed as f64 / C as f64;    
}

/// generate a uniform random number in [0,1]
/// following x(i+1) = a * x(i) mod c with a = pow(7,5) and
/// c = pow(2,63) - 1.
fn ranl(seed: &mut i64) -> f64 {
    const A: i64 = 16807;
    const C: i64 = 9223372036854775807;
    const Q: i64 = 548781581296767;
    const R: i64 = 12838;

    assert!(0 < *seed);
    assert!(*seed < C);

    let h = *seed / Q;
    let l = *seed % Q;
    let t = A * l - R * h;
    if t> 0 {
        *seed = t;
    } else {
        *seed = C + t;
    }
    return *seed as f64 / C as f64;    
}


pub fn run() {
    let n: usize = 1000000;
    let divisor = 100;
    let mut seed: i32 = 42;

    // create directory
    let output_dir = PathBuf::from("data").join("dart");
    create_dir_all(&output_dir).unwrap();
    // initialize file to write to
    let file = File::create(output_dir.join("dart.csv")).unwrap();
    let mut writer = BufWriter::new(file);
    writeln!(writer, "x,y,inside").unwrap();

    let mut ic: usize = 0;
    for i in 0..n {
        let x = ranf(&mut seed);
        let y = ranf(&mut seed);
        let inside = x * x + y * y < 1.0;
        if inside {ic += 1; }
        if i % divisor == 0 {
            writeln!(writer, "{:.3},{:.3},{}", x, y, inside as u8).unwrap();
        }
    }

    println!("Estimated pi is {}", 4.0 * ic as f64 / n as f64);

    let status = Command::new("uv")
    .arg("run")
    .arg("scripts/dart.py")
    .status()
    .expect("Failed to run plotting script");

    assert!(status.success(), "Python plotting failed");


}




/// tests
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranf_known_sequence_from_seed_1() {
        // 16807^k mod (2^31 - 1)
        let mut s = 1;
        for &w in &[16807, 282475249, 1622650073, 984943658] {
            ranf(&mut s);
            assert_eq!(s, w);
        }
    }

    #[test]
    fn ranf_park_miller_check() {
        // Park & Miller (1988): from seed 1, the 10000th value must be 1043618065
        let mut s = 1;
        for _ in 0..10_000 { ranf(&mut s); }
        assert_eq!(s, 1043618065);
    }

    #[test]
    fn ranl_matches_direct_u128_arithmetic() {
        let c: u128 = (1u128 << 63) - 1;
        let mut s: i64 = 123456789;
        let mut direct: u128 = 123456789;
        for _ in 0..1_000_000 {
            ranl(&mut s);
            direct = 16807 * direct % c;
            assert_eq!(s as u128, direct);
        }
    }

    #[test]
    #[should_panic]
    fn zero_seed_is_rejected() { let mut s = 0; ranf(&mut s); }

    #[test]
    fn ranl_with_a_7_5_multiplier_is_always_divisible_by_49() {
        let mut s: i64 = 987654321;
        ranl(&mut s);
        for _ in 0..1000 { ranl(&mut s); assert_eq!(s % 49, 0); }
    }
}