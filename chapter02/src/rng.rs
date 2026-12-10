/// Random number generators
/// 


pub mod uniform;
pub mod distributions;
pub use uniform::run;



pub trait RNG {
    fn eval(&self, x: f64) -> f64;
}