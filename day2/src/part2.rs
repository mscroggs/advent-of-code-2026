use std::collections::HashMap;
use std::fs::File;
use std::io::{prelude::*, BufReader};

fn solve(instructions: &str) -> i32 {
    let mut sorted_instructions = String::new();

    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        for _ in 0..instructions.chars().filter(|i| *i == c).count() {
            sorted_instructions.push(c);
        }
    }

    solve_part1(&sorted_instructions)
}

fn solve_part1(instructions: &str) -> i32 {

    let mut positions = HashMap::new();
    positions.insert('r', 0);
    positions.insert('o', 1);
    positions.insert('y', 2);
    positions.insert('g', 3);
    positions.insert('b', 4);
    positions.insert('v', 5);

    let mut distance = 0;
    let mut current = 'r';

    for c in instructions.chars() {
        let d = positions[&c] - positions[&current];
        distance += if d > 0 { d } else { 6 + d };
        current = c;
    }

    distance
}

fn main() {
    let file = File::open("input").unwrap();
    let reader = BufReader::new(file);
    let instructions = reader.lines().next().unwrap().unwrap();
    println!("{}", solve(&instructions));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test() {
        assert_eq!(solve("rybryb"), 32);
        assert_eq!(solve("vrvbvg"), 33);
        assert_eq!(solve("groovyyoyo"), 55);
        assert_eq!(solve("roygbvroygbvroygbv"), 103);
    }
}
