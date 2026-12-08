use primitive_benchmarker::Benchmark;
use std::{env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let mut input = Input::new(input.trim_end());
    println!("Part 1: {}", Benchmark::new(|| run(&input)));
    input.start += 100000000000000;
    println!("Part 2: {}", Benchmark::new(|| run(&input)));
}

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn new(input: &str) -> Self {
        let lines: Vec<_> = input
            .lines()
            .map(|l| l.split(" ").last().unwrap())
            .collect();

        Input {
            seed: lines[0].to_string(),
            start: lines[1].parse().unwrap(),
            length: lines[2].parse().unwrap(),
        }
    }
}

//I don't even know how to describe what I did here
fn run(input: &Input) -> String {
    let pos = input.start;
    let seed: Vec<char> = input.seed.chars().collect();
    let mut result = String::new();
    for i in 0..input.length {
        let mut pos = pos + i;
        while pos > 8 {
            let n = get_n(pos);
            let last_pos = 8 + sum(n);
            let offset = (last_pos) - pos;
            pos = last_pos - (sum(n - 1) + 8) + offset;
        }
        result.push(seed[pos - 1]);
    }

    result
}

//finds n in: sum = n(n+1)/2, this finds the n in which the pos is generated from
fn get_n(pos: usize) -> usize {
    ((2f32 * (pos as f32 - 8f32) + 0.25).sqrt() - 0.5).ceil() as usize
}

fn sum(pos: usize) -> usize {
    (pos * (pos + 1)) / 2
}
