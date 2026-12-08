# Chapter 01

Simulations from Chapter 1 of Pang's *An Introduction to Computational Physics*.

## Usage

```sh
cargo run --release -- <COMMAND>
```

| Command | Description |
|---|---|
| `particle` | Simple harmonic oscillator |
| `raindrop [--freefall]` | Falling raindrop with drag over several m/k ratios (`--freefall` disables drag) |
| `comet` | Comet orbiting the sun, with time-step analysis |
| `motorcycle` | Motorcycle simulation |
| `darts` | Estimate π by random dart throws |
| `abacus --equation "<lhs> <op> <rhs>"` | Evaluate an equation on an abacus, e.g. `"3 + 5"` |

Run `cargo run -- --help` for details.

## Tests

```sh
cargo test              # all tests
cargo test abacus       # one module (abacus, comet)
```
