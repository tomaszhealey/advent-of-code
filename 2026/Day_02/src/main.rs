use primitive_benchmarker::Benchmark;
use std::{collections::HashMap, env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let input = input.trim_end();

    println!("Part 1: {}", Benchmark::new(|| part1(&input)));

    //assumes that input has all colours so jump between colours is always 5
    println!("Part 2: {}", Benchmark::new(|| input.len() * 6 - 5));
}

fn part1(instr: &str) -> usize {
    let mut pos = 0;
    let map = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut distance = 0usize;
    for c in instr.chars() {
        let next = map[&c];
        if next > pos {
            distance += next - pos;
        } else {
            distance += 6 - pos + next;
        }

        pos = next;
    }

    distance
}
