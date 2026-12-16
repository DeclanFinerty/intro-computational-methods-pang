/// exercises for chapter 2
/// 


pub mod millikan;
pub mod millikan_error;
pub mod lagrange_example;
pub mod ls_bessel;


pub trait Exercises {
    fn eval(&self, x: f64) -> f64;
}