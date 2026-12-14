/// exercises for chapter 2
/// 


pub mod millikan;
pub mod lagrange_example;


pub trait Exercises {
    fn eval(&self, x: f64) -> f64;
}