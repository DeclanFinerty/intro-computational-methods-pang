/// Random number generators
/// 


pub mod uniform;
pub mod distributions;
pub mod percolation;

pub use uniform::run;
pub use percolation::lattice;


pub trait RNG {
    fn eval(&self, x: f64) -> f64;
}