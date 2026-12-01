use std::collections::HashMap;
use std::fs::File;
use std::io::{prelude::*, BufReader};

fn solve(filename: &str) -> i32 {
    let file = File::open(filename).unwrap();
    let reader = BufReader::new(file);

    let mut counts = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let n = line.parse::<i32>().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }
    let mut result = 1;
    let large = *counts.values().max().unwrap() + 1;
    for _ in 0..3 {
        let m = *counts.values().min().unwrap();
        for i in counts.iter_mut() {
            if *i.1 == m {
                result *= i.0;
                *i.1 = large;
                break;
            }
        }
    }
    result
}

fn main() {
    println!("{}", solve("input"));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test() {
        let solution = solve("test_input");
        assert_eq!(solution, 193050);
    }
}
