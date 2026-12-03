use primitive_benchmarker::Benchmark;
use std::{env, fs};

fn main() {
    let file_path = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("input.txt"));
    let input = fs::read_to_string(file_path).expect("Error reading file.");

    //Parse input into 2D Vector of booleans (Trees are true)
    let input = Benchmark::elapsed("Parsed Input", || {
        input
            .trim_end()
            .lines()
            .map(|row| row.chars().map(|c| c == '#').collect::<Vec<bool>>())
            .collect::<Vec<Vec<bool>>>()
    });

    let part1 = Benchmark::new(|| part1(&input));
    println!("Part 1: {}", part1);
    let (more_squares, elapsed) = Benchmark::new(|| part2(&input)).to_tuple();
    println!(
        "Part 2: {}, Elapsed: {:2?}",
        more_squares + part1.get_output(),
        elapsed
    );
}

fn part1(map: &Vec<Vec<bool>>) -> usize {
    let mut squares = 0usize;
    let cols = map[0].len();
    let rows = map.len();

    for i in 0..rows {
        for j in 0..cols {
            if !map[i][j] {
                continue;
            }

            for edge_length in 1..cols {
                if i + edge_length >= rows || j + edge_length >= cols {
                    break;
                }

                if map[i + edge_length][j]
                    && map[i][j + edge_length]
                    && map[i + edge_length][j + edge_length]
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn part2(map: &Vec<Vec<bool>>) -> usize {
    let mut squares = 0usize;
    let cols = map[0].len() as isize;
    let rows = map.len() as isize;

    for i in 0..rows {
        for j in 0..cols {
            if !map[i as usize][j as usize] {
                continue;
            }

            for dy in 1..rows {
                for dx in 1..cols {
                    let pos = (j, i);
                    let steps = (dx, dy);
                    if is_square(pos, steps, map, rows, cols) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

fn is_square(
    mut pos: (isize, isize),
    mut steps: (isize, isize),
    map: &Vec<Vec<bool>>,
    rows: isize,
    cols: isize,
) -> bool {
    //checks if the square would be within the grids' boundaries
    if pos.0 - steps.1 < 0 || pos.0 + steps.0 >= rows || pos.1 + steps.0 + steps.1 >= cols {
        return false;
    }

    //check each point clockwise
    let ops = [(1, 1), (-1, 1), (-1, -1)];
    for r in 0..3 {
        pos = (pos.0 + (steps.0 * ops[r].0), pos.1 + (steps.1 * ops[r].1));
        if !map[pos.1 as usize][pos.0 as usize] {
            return false;
        }
        steps = (steps.1, steps.0);
    }
    true
}
