use std::collections::HashMap;
use std::fs;

type Mat = ((i64, i64, i64), (i64, i64, i64), (i64, i64, i64));

fn matrix_inv(a: (i64, i64, i64), b: (i64, i64, i64), c: (i64, i64, i64)) -> (Mat, i64) {
    (
        (
            (
                (b.1 * c.2 - b.2 * c.1),
                (-a.1 * c.2 + a.2 * c.1),
                (a.1 * b.2 - a.2 * b.1),
            ),
            (
                (-b.0 * c.2 + b.2 * c.0),
                (a.0 * c.2 - a.2 * c.0),
                (-a.0 * b.2 + a.2 * b.0),
            ),
            (
                (b.0 * c.1 - b.1 * c.0),
                (-a.0 * c.1 + a.1 * c.0),
                (a.0 * b.1 - a.1 * b.0),
            ),
        ),
        (a.0 * b.1 * c.2 - a.0 * b.2 * c.1 - a.1 * b.0 * c.2 + a.1 * b.2 * c.0 + a.2 * b.0 * c.1
            - a.2 * b.1 * c.0),
    )
}

fn solve(input: &str, set_positions: &str, target: usize) -> String {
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

    let mut ids_by_position = HashMap::new();
    let mut positions_by_id = HashMap::new();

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
                    let left = ids_by_position[&(0, j - 1)];
                    for (id, c) in &connections {
                        if (c.len() == 3 || c.len() == 2)
                            && c.contains(&left)
                            && !positions_by_id.contains_key(id)
                        {
                            result = Some(*id);
                            break;
                        }
                    }
                }
            } else {
                let below = ids_by_position[&(i - 1, j)];
                if j == 0 {
                    for (id, c) in &connections {
                        if (c.len() == 3 || c.len() == 2)
                            && c.contains(&below)
                            && !positions_by_id.contains_key(id)
                        {
                            result = Some(*id);
                            break;
                        }
                    }
                } else {
                    let left = ids_by_position[&(i, j - 1)];
                    for (id, c) in &connections {
                        if c.contains(&below)
                            && c.contains(&left)
                            && !positions_by_id.contains_key(id)
                        {
                            result = Some(*id);
                            break;
                        }
                    }
                }
            }
            if let Some(id) = result {
                positions_by_id.insert(id, (i, j));
                ids_by_position.insert((i, j), id);
            } else {
                panic!("Could not next point");
            }
        }
    }

    let mut pos = vec![];
    for p in set_positions.split("\n") {
        if p.is_empty() {
            continue;
        }
        let p = p.split("->").collect::<Vec<&str>>();
        let id = p[0].parse::<usize>().unwrap();
        let c = p[1]
            .split(",")
            .map(|i| i.parse::<i64>().unwrap())
            .collect::<Vec<i64>>();
        let c = (c[0], c[1]);
        pos.push((
            (positions_by_id[&id].0 as i64, positions_by_id[&id].1 as i64),
            c,
        ));
    }

    // pos[*].1.0 = (origin.0 + dx.0 * pos[*].0.0 + dy.0 * pos[*].0.1
    //
    // (pos[0].1.0) = (1, pos[0].0.0, pos[0].0.1) (origin.0)
    // (pos[1].1.0) = (1, pos[1].0.0, pos[1].0.1) (dx.0)
    // (pos[2].1.0) = (1, pos[2].0.0, pos[2].0.1) (dy.0)

    let (minv, mdet) = matrix_inv(
        (1, pos[0].0.0, pos[0].0.1),
        (1, pos[1].0.0, pos[1].0.1),
        (1, pos[2].0.0, pos[2].0.1),
    );

    let origin = (
        (minv.0.0 * pos[0].1.0 + minv.0.1 * pos[1].1.0 + minv.0.2 * pos[2].1.0) / mdet,
        (minv.0.0 * pos[0].1.1 + minv.0.1 * pos[1].1.1 + minv.0.2 * pos[2].1.1) / mdet,
    );
    let dx = (
        (minv.1.0 * pos[0].1.0 + minv.1.1 * pos[1].1.0 + minv.1.2 * pos[2].1.0) / mdet,
        (minv.1.0 * pos[0].1.1 + minv.1.1 * pos[1].1.1 + minv.1.2 * pos[2].1.1) / mdet,
    );
    let dy = (
        (minv.2.0 * pos[0].1.0 + minv.2.1 * pos[1].1.0 + minv.2.2 * pos[2].1.0) / mdet,
        (minv.2.0 * pos[0].1.1 + minv.2.1 * pos[1].1.1 + minv.2.2 * pos[2].1.1) / mdet,
    );

    let p = (
        positions_by_id[&target].0 as i64,
        positions_by_id[&target].1 as i64,
    );
    format!(
        "{},{}",
        origin.0 + dx.0 * p.0 + dy.0 * p.1,
        origin.1 + dx.1 * p.0 + dy.1 * p.1,
    )
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    println!("{}", solve(&input, "1->47,30\n2->29,59\n3->56,35", 2026));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn day1_part2_test() {
        assert_eq!(
            solve(
                "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
                "1->11,20\n2->10,22\n3->12,20",
                7
            ),
            "12,22"
        );
        assert_eq!(
            solve(
                "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n",
                "1->11,20\n2->10,22\n3->12,20\n",
                7
            ),
            "12,22"
        );
    }
}
