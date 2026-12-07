use crate::Location::{Between, Coord, Offset};
use primitive_benchmarker::Benchmark;
use std::{
    collections::{HashMap, VecDeque},
    env, fs,
};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");
    let input = parse(input.trim_end());
    println!("Part 1: {}", Benchmark::new(|| part1(input)));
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
    Coord(&'a str, Vector),
    Offset(&'a str, Vector, &'a str),
    Between(&'a str, &'a str, &'a str),
}

fn parse<'a>(input: &'a str) -> Vec<Location<'a>> {
    input
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<&str>>())
        .map(|line| match line.len() {
            4 => Coord(line[0], Vector::new(line[3])),
            5 => Offset(line[0], Vector::new(line[2]), line[4]),
            6 => Between(line[0], line[3], line[5]),
            _ => panic!(),
        })
        .collect()
}

fn part1(places: Vec<Location>) -> String {
    let mut queue = VecDeque::from(places);
    let mut points = HashMap::new();

    while !points.contains_key("SHOVEL") {
        let instr = queue.pop_front().unwrap();
        match instr {
            Coord(id, location) => {
                points.insert(id, location);
            }
            Offset(id, offset, dep) => {
                if points.contains_key(&dep) {
                    points.insert(id, offset.add(points.get(&dep).unwrap()));
                } else {
                    queue.push_back(instr);
                }
            }
            Between(id, dep1, dep2) => {
                if points.contains_key(&dep1) && points.contains_key(&dep2) {
                    let (l1, l2) = (points.get(dep1).unwrap(), points.get(dep2).unwrap());
                    points.insert(id, l1.add(&l2.sub(l1).half()));
                } else {
                    queue.push_back(instr);
                }
            }
        }
    }

    let loc = points.get("SHOVEL").unwrap();
    format!("{},{}", loc.x, loc.y)
}
