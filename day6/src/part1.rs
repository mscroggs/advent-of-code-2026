use std::collections::HashMap;
use std::fs;

fn solve(input: &str) -> usize {
    let mut connections = HashMap::new();
    for line in input.split("\n") {
        if line.is_empty() {
            continue;
        }
        let line = line.split("-").collect::<Vec<&str>>();
        let a = line[0].parse::<usize>().unwrap();
        for b in line[1].split(",").map(|i| i.parse::<usize>().unwrap()) {
            connections.entry(a).or_insert(vec![]).push(b);
            connections.entry(b).or_insert(vec![]).push(a);
        }
    }
    let size = {
        let mut size: usize = 0;
        while size.pow(2) < connections.len() {
            size += 1;
        }
        size
    };

    let mut positions = HashMap::new();
    let mut visited = vec![];

    for i in 0..size {
        for j in 0..size {
            let mut result = None;
            if i == 0 {
                if j == 0 {
                    for (id, c) in &connections {
                        if c.len() == 2 {
                            result = Some(*id);
                            break;
                        }
                    }
                } else {
                    let left = positions[&(0, j - 1)];
                    for (id, c) in &connections {
                        if (c.len() == 3 || c.len() == 2)
                            && c.contains(&left)
                            && !visited.contains(id)
                        {
                            result = Some(*id);
                            break;
                        }
                    }
                }
            } else {
                let below = positions[&(i - 1, j)];
                if j == 0 {
                    for (id, c) in &connections {
                        if (c.len() == 3 || c.len() == 2)
                            && c.contains(&below)
                            && !visited.contains(id)
                        {
                            result = Some(*id);
                            break;
                        }
                    }
                } else {
                    let left = positions[&(i, j - 1)];
                    for (id, c) in &connections {
                        if c.contains(&below) && c.contains(&left) && !visited.contains(id) {
                            result = Some(*id);
                            break;
                        }
                    }
                }
            }
            if let Some(id) = result {
                visited.push(id);
                positions.insert((i, j), id);
            } else {
                panic!("Could not next point");
            }
        }
    }

    positions[&((size - 1) / 2, (size - 1) / 2)]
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
        assert_eq!(solve("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"), 6);
        assert_eq!(solve("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n"), 6);
    }
}
