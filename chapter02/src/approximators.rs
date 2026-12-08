/// approximation of a function
/// least-squares approximation
/// 


mod least_squares;

pub use least_squares::orthogonal_polynomial_fit;


pub trait Approximator {
    fn eval(&self, x: f64) -> f64;
}