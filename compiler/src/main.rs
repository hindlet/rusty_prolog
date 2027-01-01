mod front_end;
use std::{fs, path::Path};

use clap::Parser;
mod m0_compiler;
mod m1_compiler;
mod m2_compiler;


fn string_to_char(x: String) -> char {
    x.chars().next().expect("string is empty")
}

/// runs on a program string to remove comments and empty lines, used for tests
fn sanitise_program_string(x: &str) -> String {
    let no_tabs_line = x.replace("\t", "").replace("    ", "");
    let lines: Vec<&str> = no_tabs_line.split("\n").collect();
    let mut new_lines = Vec::new();

    for line in lines {
        let split_line: Vec<&str> = line.split("%").collect();
        if split_line[0].is_empty() {continue;}
        new_lines.push(split_line[0].trim().to_string());
    }

    new_lines.join("\n")
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct CompilerArgs {
    /// Path to the prolog file to compile
    source_path: String,

    /// Index of the machine you want to compile to: M0, M1, M2, M3, or Prolog
    #[arg(short, long, default_value_t = "M0".to_string())]
    machine: String,
}

#[derive(Debug, PartialEq)]
pub struct CompilerError(String);
impl CompilerError {
    pub fn new<T: ToString>(message: T) -> Self {
        CompilerError(message.to_string())
    }
}


fn main() -> Result<(), CompilerError> {
    let args = CompilerArgs::parse();

    let path = Path::new(&args.source_path);

    if let Some(ext) = path.extension() {
        if ext != "pro" {
            return Err(CompilerError::new(format!("Incorrect file extension: should be .pro, found {:?}", ext)));
        }
    } else {return Err(CompilerError::new("Missing file extension"));}

    if !path.exists() {
        return Err(CompilerError::new("Source file does not exist"));
    }

    let src = fs::read_to_string(args.source_path).unwrap();


    Ok(())
}
