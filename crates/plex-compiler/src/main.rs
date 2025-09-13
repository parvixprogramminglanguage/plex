use plex_lexer::Lexer;
use std::env;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        std::process::exit(1);
    }

    let filename = &args[1];
    let source = fs::read_to_string(filename)?;

    println!("Lexing file: {}", filename);
    let mut lexer = Lexer::new(&source, Some(filename.clone()));
    let tokens = lexer.tokenize()?;

    println!("Tokens:");
    for token in tokens {
        println!("  {}", token);
    }

    Ok(())
}
