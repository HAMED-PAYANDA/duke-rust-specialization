use std::env;
use std::process;

enum FileSize {
    Bytes(u64),
    Kilobytes(f64),
    Megabytes(f64),
    Gigabytes(f64),
}

impl FileSize {
    fn from_str(input: &str) -> Result<Self, String> {
        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.len() != 2 {
            return Err(String::from(
                "Invalid format. Expected '<number> <unit>', e.g., \"24 mb\".",
            ));
        }

        let number_str = parts[0];
        let unit = parts[1].to_lowercase();

        match unit.as_str() {
            "b" | "byte" | "bytes" => {
                let bytes: u64 = number_str.parse().map_err(|_| {
                    format!(
                        "Invalid byte value '{}'. Expected a non-negative integer.",
                        number_str
                    )
                })?;
                Ok(FileSize::Bytes(bytes))
            }
            "kb" | "kilobyte" | "kilobytes" => {
                Ok(FileSize::Kilobytes(parse_non_negative_f64(number_str)?))
            }
            "mb" | "megabyte" | "megabytes" => {
                Ok(FileSize::Megabytes(parse_non_negative_f64(number_str)?))
            }
            "gb" | "gigabyte" | "gigabytes" => {
                Ok(FileSize::Gigabytes(parse_non_negative_f64(number_str)?))
            }
            _ => Err(format!(
                "Unrecognized unit '{}'. Supported units: b, kb, mb, gb.",
                parts[1]
            )),
        }
    }

    fn to_bytes(&self) -> Result<u64, String> {
        let bytes_f64 = match *self {
            FileSize::Bytes(b) => return Ok(b),
            FileSize::Kilobytes(kb) => kb * 1_000.0,
            FileSize::Megabytes(mb) => mb * 1_000_000.0,
            FileSize::Gigabytes(gb) => gb * 1_000_000_000.0,
        };

        if !bytes_f64.is_finite() || bytes_f64 >= u64::MAX as f64 {
            return Err(String::from("File size is too large to represent."));
        }

        Ok(bytes_f64.round() as u64)
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct Sizes {
    bytes: String,
    kilobytes: String,
    megabytes: String,
    gigabytes: String,
}

impl Sizes {
    fn new(input: &str) -> Result<Self, String> {
        let file_size = FileSize::from_str(input)?;
        let total_bytes = file_size.to_bytes()?;

        Ok(Sizes {
            bytes: format!("{} bytes", total_bytes),
            kilobytes: format!("{} kilobytes", total_bytes / 1_000),
            megabytes: format!("{} megabytes", total_bytes / 1_000_000),
            gigabytes: format!("{} gigabytes", total_bytes / 1_000_000_000),
        })
    }
}

fn parse_non_negative_f64(s: &str) -> Result<f64, String> {
    let val: f64 = s
        .parse()
        .map_err(|_| format!("Invalid number '{}'.", s))?;

    if !val.is_finite() || val < 0.0 {
        return Err(format!(
            "Invalid number '{}'. Size must be a non-negative finite number.",
            s
        ));
    }

    Ok(val)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // args[0] is the binary path; args[1] is the quoted size argument
    let input = match args.get(1) {
        Some(arg) => arg,
        None => {
            eprintln!("Usage: cargo run \"<size> <unit>\" (e.g., cargo run \"24 mb\")");
            process::exit(1);
        }
    };

    match Sizes::new(input) {
        Ok(sizes) => println!("{:?}", sizes),
        Err(err) => {
            eprintln!("Error: {}", err);
            process::exit(1);
        }
    }
}