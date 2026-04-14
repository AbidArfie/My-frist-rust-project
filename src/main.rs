mod evaluator;
mod parser;
mod tokenizer;

use anyhow::Result;
use std::io::{self, Write};

fn main() -> Result<()> {
    println!("🧮 MathParser - Enter expressions (type 'exit' to quit)");
    println!("   Examples: 2+3, (5-2)*4, 10/2+3*4\n");

    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input == "exit" {
            println!("Goodbye!");
            break;
        }

        if input.is_empty() {
            continue;
        }

        match evaluator::evaluate(input) {
            Ok(result) => println!("= {}\n", result),
            Err(e) => println!("Error: {}\n", e),
        }
    }

    Ok(())
}
