use std::fs;

fn solve(input: &str) -> i32 {
    let mut hashes = vec![];
    for (y, row) in input.split('\n').enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                hashes.push((x, y));
            }
        }
    }

    let mut count = 0;

    let size = (
        *hashes.iter().map(|(x, _)| x).max().unwrap(),
        *hashes.iter().map(|(_, y)| y).max().unwrap(),
    );
    for (x, y) in &hashes {
        for dx in 1..=size.0 - x {
            for dy in 0..=*x {
                if hashes.contains(&(x + dx, y + dy))
                    && hashes.contains(&(x + dx - dy, y + dy + dx))
                    && hashes.contains(&(x - dy, y + dx))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    println!("{}", solve(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test() {
        assert_eq!(solve("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 6);
        assert_eq!(
            solve("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
        assert_eq!(solve("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            solve("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}
