use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, prelude::*};

fn solve(input: &str) -> usize {
    'a: for i in 1..input.len() {
        let mut qs = HashMap::new();
        for ((ci, c), (di, d)) in input
            .chars()
            .enumerate()
            .zip(input.chars().enumerate().skip(i))
        {
            let c = if let Some(cc) = qs.get(&ci) { *cc } else { c };
            if d == '?' {
                qs.insert(di, c);
            }
            if c != '?' && d != '?' && c != d {
                continue 'a;
            }
        }
        return i;
    }
    input.len()
}

fn main() {
    let file = File::open("input").unwrap();
    let reader = BufReader::new(file);
    let mut total = 0;
    for line in reader.lines() {
        total += solve(&line.unwrap());
    }
    println!("{total}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part1_test() {
        assert_eq!(solve("rgbrgbrgbr"), 3);
        assert_eq!(solve("?rv"), 2);
        assert_eq!(solve("o??v???y"), 5);
        assert_eq!(solve("??bg?v??"), 4);
        assert_eq!(solve("??b?????"), 1);
        assert_eq!(solve("???"), 1);
    }
}
