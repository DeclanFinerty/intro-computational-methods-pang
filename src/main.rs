use clap::Parser;

mod particle;


#[derive(Parser)]
struct Cli {
    /// The pattern to look for
    /// can be particle or raindrop
    pattern: String,
}

fn main() {

    let args = Cli::parse();

    if args.pattern == "particle" {
        particle::particle_one_d();
    } else if args.pattern == "raindrop" {
        particle::raindrop();
    }
    
}
