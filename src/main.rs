use clap::{Parser, command, arg};

/// Echo the given text to stdout
#[derive(Parser, Debug)]
#[command(
    author = "Rafał Maculewicz",
    version = "1.0.0",
    about = "Echo the given text to stdout",
    long_about = "Learning and testing the clap crate in rust. This is a simple command-line tool that echoes the given text to stdout. It can be used to echo text to the terminal or to redirect the output to a file."
)]
struct Args {
    /// Text to echo
    #[arg(required = true)]
    text: Vec<String>,

    /// Do not append a newline character
    #[arg(short = 'n', long = "no-newline")]
    omit_newline: bool,
}

fn main() {
    let args = Args::parse();

    print!("{}", args.text.join(" "));
    if !args.omit_newline {
        print!("\n");
    }
}
