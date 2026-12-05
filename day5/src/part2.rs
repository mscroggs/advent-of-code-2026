use std::collections::HashSet;
use std::fs;

fn press_button(x: usize, button: &str) -> usize {
    if button == "[bksp]" {
        x / 10
    } else if button == "[oct]" {
        let mut n = 0;
        while usize::pow(8, n) <= x {
            n += 1;
        }
        let mut rem = x;
        let mut out = 0;
        while n > 0 {
            n -= 1;
            let k = rem / usize::pow(8, n);
            rem -= k * usize::pow(8, n);
            out *= 10;
            out += k;
        }
        out
    } else if button[..2] == *"[*" {
        x * button[2..button.len() - 1].parse::<usize>().unwrap()
    } else if button[..2] == *"[/" {
        x / button[2..button.len() - 1].parse::<usize>().unwrap()
    } else if button.len() > 4 && button[2..4] == *"->" {
        (format!("{x}").replace(&button[1..2], &button[4..5]))
            .parse::<usize>()
            .unwrap()
    } else {
        x * 10 + button[1..button.len() - 1].parse::<usize>().unwrap()
    }
}

fn solve(input: &str) -> usize {
    let buttons = input.split(" ").collect::<Vec<&str>>();

    let mut numbers = HashSet::new();
    let mut new_numbers = HashSet::new();
    new_numbers.insert(0);
    while !new_numbers.is_empty() {
        let mut new_new_numbers = HashSet::new();
        for n in &new_numbers {
            for b in &buttons {
                let m = press_button(*n, b);
                if m < 10000 && !numbers.contains(&m) && !new_numbers.contains(&m) {
                    new_new_numbers.insert(m);
                }
            }
            numbers.insert(*n);
        }
        new_numbers = new_new_numbers;
    }

    numbers.iter().sum()
}

fn main() {
    let input = fs::read_to_string("input").unwrap().replace("\n", "");
    println!("{}", solve(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test() {
        assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }

    #[test]
    fn test_button() {
        assert_eq!(press_button(0, "[3]"), 3);
        assert_eq!(press_button(3, "[3]"), 33);
        assert_eq!(press_button(3, "[4]"), 34);
    }

    #[test]
    fn test_asterisk_button() {
        assert_eq!(press_button(0, "[*3]"), 0);
        assert_eq!(press_button(3, "[*3]"), 9);
        assert_eq!(press_button(3, "[*4]"), 12);
    }

    #[test]
    fn test_slash_button() {
        assert_eq!(press_button(0, "[/3]"), 0);
        assert_eq!(press_button(3, "[/3]"), 1);
        assert_eq!(press_button(31, "[/3]"), 10);
    }

    #[test]
    fn test_arrow_button() {
        assert_eq!(press_button(0, "[0->3]"), 3);
        assert_eq!(press_button(1337, "[3->2]"), 1227);
        assert_eq!(press_button(1337, "[1->2]"), 2337);
    }

    #[test]
    fn test_oct_button() {
        assert_eq!(press_button(123, "[oct]"), 173);
        assert_eq!(press_button(173, "[oct]"), 255);
    }

    #[test]
    fn test_bksp_button() {
        assert_eq!(press_button(1, "[bksp]"), 0);
        assert_eq!(press_button(123, "[bksp]"), 12);
        assert_eq!(press_button(2173, "[bksp]"), 217);
    }
}
