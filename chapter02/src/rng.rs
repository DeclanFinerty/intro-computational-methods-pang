//! Random number generators 


pub mod uniform;
pub mod distributions;
pub mod percolation;


pub trait RNG {
    fn eval(&self, x: f64) -> f64;
}