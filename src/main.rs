//! Rust-native GPU tensors on Rune's `rune-gpu`: kernels, a burn backend, and safetensors loading for training and inference.

use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(name = "tenz", version, about)]
struct Cli {}

fn main() -> ExitCode {
    let Cli {} = Cli::parse();
    ExitCode::SUCCESS
}
