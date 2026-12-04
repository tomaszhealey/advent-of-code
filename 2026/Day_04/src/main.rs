use primitive_benchmarker::Benchmark;
use std::{env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let input = input.trim_end();
    println!("Part 1: {}", Benchmark::new(|| part1(&input)));
    println!(
        "Part 2: {}",
        Benchmark::new(|| part1(&input.lines().collect::<Vec<&str>>().join("")))
    );
}

fn part1(barcodes: &str) -> usize {
    let mut cost = 0usize;
    for barcode in barcodes.lines() {
        let barcode = barcode.chars().collect::<Vec<char>>();

        'instr: for length in 1..=barcode.len() {
            let mut instrs = vec!['?'; length];

            for chunk in barcode.chunks(length) {
                for i in 0..chunk.len() {
                    if chunk[i] == '?' {
                        continue;
                    } else if instrs[i] == '?' {
                        instrs[i] = chunk[i]
                    } else if instrs[i] != chunk[i] {
                        continue 'instr;
                    }
                }
            }

            cost += length;
            break;
        }
    }

    cost
}
