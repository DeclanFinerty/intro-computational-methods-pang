use clap::{Parser, Subcommand};

mod interpolators;
mod approximators;
mod exercises;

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
    
}

fn main() {

    let args = Cli::parse();

    match &args.command {
        Commands::Millikan => {
            exercises::millikan::run();
        },
        Commands::Spline => {
            interpolators::spline::run(100);
        }
    }
    
}
