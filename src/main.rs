use clap::{Parser, Subcommand};

mod particle;
mod comet;
mod motorcycle;
mod dart;
mod abacus;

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
    /// Dart simulation to estimate pi
    Darts,
    /// Abacus simulation
    Abacus {
        #[arg(long)]
        ///String equation to be evaluated on the abacus.  
        /// Needs to be of form "lhs operator rhs", e.g., "3 + 5"
        equation: String
    },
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
        Commands::Darts => {
            dart::darts();
        }
        Commands::Abacus { equation } => {
            abacus::abacus(equation);
        }
    }
    
}
