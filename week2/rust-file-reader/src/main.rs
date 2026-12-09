use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, ErrorKind};
use std::process;

fn read_file(file_path: &str) {
    let file = File::open(file_path);
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            match error.kind() {
                ErrorKind::NotFound => {
                    eprintln!("File not found '{}': {}", file_path, error);
                }
                ErrorKind::PermissionDenied => {
                    eprintln!("Permission denied '{}': {}", file_path, error);
                }
                _ => {
                    eprintln!("Error opening '{}': {}", file_path, error);
                }
            }
            process::exit(1);
        }
    };

    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => {
                eprintln!("Error reading line: {}", error);
                process::exit(1);
            }
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file_path = match args.get(1) {
        Some(path) => path,
        None => {
            eprintln!("Usage: {} <file_path>", args[0]);
            process::exit(1);
        }
    };

    read_file(file_path);
}
