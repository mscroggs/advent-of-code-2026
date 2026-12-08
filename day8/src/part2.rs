use std::fs;

fn solve(input: &str, add: usize) -> String {
    let input = input
        .split("\n")
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();

    assert_eq!(input[0][..6], *"Seed: ");
    let seed = input[0][6..].chars().collect::<Vec<_>>();
    assert_eq!(input[1][..16], *"Password start: ");
    let start = input[1][16..].parse::<usize>().unwrap() + add;
    assert_eq!(input[2][..17], *"Password length: ");
    let length = input[2][17..].parse::<usize>().unwrap();

    let mut target = (start - 1..start + length - 1).collect::<Vec<_>>();

    loop {
        let m = *target.iter().max().unwrap();
        let mut n = 0;
        while seed.len() + n * (n + 1) / 2 <= m {
            n += 1000;
        }
        if n > 0 {
            n -= 1000;
        }
        while seed.len() + n * (n + 1) / 2 <= m {
            n += 1;
        }
        if n == 0 {
            break;
        }

        target = target
            .iter()
            .map(|i| {
                if *i >= seed.len() + (n - 1) * n / 2 && *i < seed.len() + n * (n + 1) / 2 {
                    2 * n - 2 + seed.len() + (n - 1) * n / 2 - i
                } else {
                    *i
                }
            })
            .collect();
    }

    target.iter().map(|i| seed[*i]).collect()
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    println!("{}", solve(&input, 100000000000000));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test_part1_result() {
        assert_eq!(
            solve("Seed: abcde\nPassword start: 60\nPassword length: 8", 0),
            "dceacbed"
        );
    }

    #[test]
    fn day1_part2_test() {
        assert_eq!(
            solve(
                "Seed: abcde\nPassword start: 60\nPassword length: 8",
                100000000000000
            ),
            "edebcaac"
        );
    }
}
