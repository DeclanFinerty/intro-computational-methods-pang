///
/// lagrange interpolation
/// upward-downward interpolation


mod lagrange;
mod upward_downward;

pub use lagrange::lagrange;
pub use upward_downward::upward_downward;
pub use spline::*;


pub trait Interpolator {
    fn eval(&self, x: f64) -> f64;
}