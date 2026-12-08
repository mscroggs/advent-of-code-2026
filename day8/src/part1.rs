use std::fs;

fn solve(input: &str) -> String {
    let input = input
        .split("\n")
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();

    assert_eq!(input[0][..6], *"Seed: ");
    let mut pword = input[0][6..].to_string();
    assert_eq!(input[1][..16], *"Password start: ");
    let start = input[1][16..].parse::<usize>().unwrap();
    assert_eq!(input[2][..17], *"Password length: ");
    let length = input[2][17..].parse::<usize>().unwrap();

    let mut i = 0;
    while pword.len() < start + length - 1 {
        let next = pword[i..2 * i + 1].chars().rev().collect::<String>();
        pword += &next;
        i += 1;
    }

    pword[start - 1..start + length - 1].to_string()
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
            solve("Seed: abcde\nPassword start: 60\nPassword length: 8"),
            "dceacbed"
        );
    }
}
