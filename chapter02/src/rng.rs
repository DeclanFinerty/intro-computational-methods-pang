/// Random number generators
/// 





pub trait RNG {
    fn eval(&self, x: f64) -> f64;
}