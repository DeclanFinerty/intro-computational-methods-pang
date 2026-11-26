use clap::{Parser, Subcommand};

mod particle;
mod comet;
mod motorcycle;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Simple harmonic oscillator simulation
    Particle,
    /// Falling raindrop with drag over multiple m/k ratios
    Raindrop {
        #[arg(long)]
        /// Enable freefall mode for the raindrop simulation, no drag
        freefall: bool,
    },
    /// Comet simulation under gravitational influence of the sun
    Comet,
    /// Motorcycle simulation
    Motorcycle,
}

fn main() {

    let args = Cli::parse();

    match &args.command {
        Commands::Particle => {
            particle::particle_one_d();
        }
        Commands::Raindrop { freefall } => {
            particle::raindrop(*freefall);
        }
        Commands::Comet => {
            comet::run_dt_analysis();
        }
        Commands::Motorcycle => {
            motorcycle::motorcycle();
        }

    }
    
}
