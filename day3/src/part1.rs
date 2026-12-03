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
        for sq_size in 1..=if size.0 - x > size.1 - y {
            size.1 - y
        } else {
            size.0 - x
        } {
            let x1 = x + sq_size;
            let y1 = y + sq_size;
            if hashes.contains(&(x1, *y))
                && hashes.contains(&(*x, y1))
                && hashes.contains(&(x1, y1))
            {
                count += 1;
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
    fn day1_part1_test() {
        assert_eq!(solve("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(solve(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(solve(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(solve("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);

        assert_eq!(solve("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(solve("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            solve("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(solve(".##..\n.##.#\n.....\n#.##.\n..##."), 2);

        assert_eq!(solve("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(solve("#####\n#####\n#####\n#####\n#####"), 30);
    }
}
