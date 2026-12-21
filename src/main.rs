use std::fs;

fn main() {
    let file = std::env::args().nth(1).expect("Usage: rust-yaml-lite FILE");
    let text = fs::read_to_string(file).unwrap();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':') {
            println!("{key}={}", value.trim());
        }
    }
}
