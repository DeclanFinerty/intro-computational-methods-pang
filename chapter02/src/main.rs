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
        }
    }
    
}
