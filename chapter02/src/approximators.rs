/// approximation of a function
/// least-squares approximation
/// 


pub mod least_squares;


pub trait Approximator {
    fn eval(&self, x: f64) -> f64;
}