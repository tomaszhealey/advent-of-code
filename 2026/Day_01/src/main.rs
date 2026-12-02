use primitive_benchmarker::Benchmark;
use std::{collections::HashMap, env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let input = input
        .trim_end()
        .split("\n")
        .map(|id| id.parse::<usize>().unwrap())
        .collect();

    let results = Benchmark::elapsed("Sorted IDs", || part1(input));
    println!("Part 1: {}, Part 2: {}", results.0, results.1);
}

fn part1(ids: Vec<usize>) -> (usize, usize) {
    let mut accumulator: HashMap<usize, usize> = HashMap::new();
    for id in ids {
        accumulator.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut accumulator = accumulator.iter().collect::<Vec<(&usize, &usize)>>();
    accumulator.sort_by_key(|entry| entry.1);

    let (mut part1, mut part2) = (1usize, 1usize);
    for i in 0..3 {
        part1 *= accumulator[accumulator.len() - i - 1].0;
        part2 *= accumulator[i].0;
    }

    (part1, part2)
}
