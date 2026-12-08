use crate::Location::{Between, Coord, Offset};
use primitive_benchmarker::Benchmark;
use std::{collections::HashMap, env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let input = parse(input.trim_end());
    println!("Part 1: {}", Benchmark::new(|| run(&input, true)));
    println!("Part 2: {}", Benchmark::new(|| run(&input, false)));
}

#[derive(Clone, Copy, Debug)]
struct Vector {
    x: isize,
    y: isize,
}

impl Vector {
    fn new(input: &str) -> Self {
        let mut pair = input.split(",").map(|p| p.parse().unwrap());
        Vector {
            x: pair.next().unwrap(),
            y: pair.next().unwrap(),
        }
    }

    fn add(&self, rhs: &Self) -> Self {
        Vector {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }

    fn sub(&self, rhs: &Self) -> Self {
        Vector {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }

    fn half(self) -> Self {
        Vector {
            x: self.x / 2,
            y: self.y / 2,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Location<'a> {
    Coord(Vector),
    Offset(Vector, &'a str),
    Between(&'a str, &'a str),
}

fn parse<'a>(input: &'a str) -> HashMap<&'a str, Location<'a>> {
    input
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<&str>>())
        .map(|line| {
            (
                line[0],
                match line.len() {
                    4 => Coord(Vector::new(line[3])),
                    5 => Offset(Vector::new(line[2]), line[4]),
                    6 => Between(line[3], line[5]),
                    _ => panic!(),
                },
            )
        })
        .collect()
}

fn run(places: &HashMap<&str, Location>, is_part1: bool) -> String {
    let target = if is_part1 { "SHOVEL" } else { "X" };
    let mut stack = vec![target];
    let mut points = HashMap::new();

    while stack.len() > 0 {
        let id = stack.pop().unwrap();
        let instr = places.get(&id).expect(&format!("Failed to get {id}"));
        match instr {
            Coord(location) => {
                points.insert(id, location.clone());
            }
            Offset(offset, dep) => {
                if points.contains_key(dep) {
                    points.insert(id, offset.add(points.get(dep).unwrap()).clone());
                } else {
                    stack.append(&mut vec![id, dep]);
                }
            }
            Between(dep1, dep2) => {
                if points.contains_key(dep1) && points.contains_key(dep2) {
                    let (l1, l2) = (points.get(dep1).unwrap(), points.get(dep2).unwrap());
                    points.insert(id, l1.add(&l2.sub(l1).half()).clone());
                } else {
                    stack.append(&mut vec![id, dep1, dep2]);
                }
            }
        }
    }

    let loc = points.get(target).unwrap();
    format!("{},{}", loc.x, loc.y)
}
