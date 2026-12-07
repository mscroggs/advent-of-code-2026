use std::collections::HashMap;
use std::fs;

fn solve(input: &str) -> String {
    let mut positions = HashMap::new();
    let lines = input
        .split("\n")
        .filter(|line| !line.is_empty())
        .map(|line| line.split(" ").collect::<Vec<_>>())
        .collect::<Vec<_>>();
    while !positions.contains_key("SHOVEL") {
        for line in &lines {
            assert_eq!(line[1], "is");
            let id = line[0];
            if positions.contains_key(id) {
                continue;
            }

            if line[2] == "at" {
                assert_eq!(line.len(), 4);
                let c = line[3].split(",").collect::<Vec<_>>();
                positions.insert(
                    id,
                    (c[0].parse::<i64>().unwrap(), c[1].parse::<i64>().unwrap()),
                );
            } else if line[2] == "between" {
                assert_eq!(line.len(), 6);
                assert_eq!(line[4], "and");
                let id0 = line[3];
                let id1 = line[5];
                if positions.contains_key(id0) && positions.contains_key(id1) {
                    positions.insert(
                        id,
                        (
                            (positions[id0].0 + positions[id1].0) / 2,
                            (positions[id0].1 + positions[id1].1) / 2,
                        ),
                    );
                }
            } else {
                assert_eq!(line.len(), 5);
                assert_eq!(line[3], "from");
                let id0 = line[4];
                if positions.contains_key(id0) {
                    let d = line[2].split(",").collect::<Vec<_>>();
                    positions.insert(
                        id,
                        (
                            positions[id0].0
                                + if d[0][..1] == *"+" { 1 } else { -1 }
                                    * d[0][1..].parse::<i64>().unwrap(),
                            positions[id0].1
                                + if d[1][..1] == *"+" { 1 } else { -1 }
                                    * d[1][1..].parse::<i64>().unwrap(),
                        ),
                    );
                }
            }
        }
    }
    format!("{},{}", positions["SHOVEL"].0, positions["SHOVEL"].1)
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    println!("{}", solve(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part1_test() {
        assert_eq!(
            solve(
                "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B"
            ),
            "10185,13797"
        );
        assert_eq!(
            solve(
                "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B\n"
            ),
            "10185,13797"
        );
    }
}
