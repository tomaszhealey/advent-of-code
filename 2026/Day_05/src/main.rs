use crate::Instruction::{Append, Bksp, Divide, Multiply, Octal, Replace};
use primitive_benchmarker::Benchmark;
use std::{collections::HashMap, env, fs};

//Run using --release
fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let instructions = parse(input.trim_end());
    println!("Part 1: {}", Benchmark::new(|| solve(&instructions, false)));
    println!("Part 2: {}", Benchmark::new(|| solve(&instructions, true)));
}

fn char_to_usize(c: &str, index: usize) -> usize {
    c.chars().nth(index).unwrap().to_digit(10).unwrap() as usize
}

#[derive(Debug)]
enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Octal(),
    Bksp(),
}

impl Instruction {
    fn execute(&self, num: usize) -> usize {
        match self {
            Append(op) => num * 10 + op,
            Multiply(op) => num * op,
            Divide(op) => num / op,
            Replace(op, op1) => num.to_string().replace(op, op1).parse().unwrap(),
            Octal() => format!("{:o}", num).parse().unwrap(),
            Bksp() => (num / 10) as usize,
        }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    for instr in input.split(" ") {
        instructions.push(match instr.len() {
            3 => Append(char_to_usize(instr, 1)),
            4 => match instr.get(1..2).unwrap() {
                "/" => Divide(char_to_usize(instr, 2)),
                "*" => Multiply(char_to_usize(instr, 2)),
                _ => panic!("Unknown Instruction: {instr}"),
            },
            5 => Octal(),
            6 => {
                if instr.get(1..2).unwrap() == "b" {
                    Bksp()
                } else {
                    Replace(
                        instr.get(1..2).unwrap().to_string(),
                        instr.get(4..5).unwrap().to_string(),
                    )
                }
            }
            _ => panic!("Unknown Instruction: {instr}"),
        });
    }

    instructions
}

fn solve(instrs: &Vec<Instruction>, is_part_2: bool) -> usize {
    let mut stack = vec![(0usize, 0usize)];
    let mut searched: HashMap<usize, usize> = HashMap::new();
    while let Some((num, depth)) = stack.pop() {
        if (!is_part_2 && depth == 4)
            || (is_part_2 && num.to_string().len() >= 5)
            || *searched.get(&num).unwrap_or(&usize::MAX) <= depth
        {
            continue;
        }

        searched.insert(num, depth);

        for instr in instrs {
            stack.push((instr.execute(num), depth + 1));
        }
    }
    searched.keys().sum()
}
