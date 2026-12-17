use clap::{Parser, Subcommand};

mod interpolators;
mod approximators;
mod exercises;
mod rng;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Plots the Millikan experiment for different examples
    Millikan,
    /// Spline example
    Spline,
    /// Estimate pi with darts
    Darts,
    /// 2D Percolation Lattice
    Percolation{
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
        /// pick n x n size of the lattice, between 1 and 1000
        n: u32,
        #[arg(long)]
        /// probability of lattice closing, from 0 to 1
        p: f64,
        #[arg(long, default_value_t = 42)]
        /// set the seed, default 42
        seed: i32,
    },
    /// Lagrange example 
    Lagrange,
    /// least squares bessel example
    LSBessel,
    /// Millikan error analysis
    MillikanError,
    /// periodic spline
    SplinePeriodic
    
}

fn main() {

    let args = Cli::parse();

    match &args.command {
        Commands::Millikan => {
            exercises::millikan::run();
        },
        Commands::Spline => {
            interpolators::spline::run(100);
        },
        Commands::Darts => {
            rng::uniform::run();
        },
        Commands::Percolation {n, p, seed} => {
            assert!((0.0..=1.0).contains(p), "p must be between 0 and 1");
            rng::percolation::run(*n as usize, *p, *seed);
        },
        Commands::Lagrange => {
            exercises::lagrange_example::run();
        },
        Commands::LSBessel => {
            exercises::ls_bessel::run();
        },
        Commands::MillikanError => {
            exercises::millikan_error::run();
        },
        Commands::SplinePeriodic => {
            interpolators::spline::run_periodic(100);
        }
    }
    
}
