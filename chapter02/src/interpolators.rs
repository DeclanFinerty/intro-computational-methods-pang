///
/// lagrange interpolation
/// upward-downward interpolation


pub mod lagrange;
mod upward_downward;
pub mod spline;
mod newton;

pub use lagrange::lagrange;
pub use upward_downward::upward_downward;
pub use spline::run;

pub trait Interpolator {
    fn eval(&self, x: f64) -> f64;
}