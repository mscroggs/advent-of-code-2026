use std::fs;

#[derive(Debug, PartialEq)]
enum Direction {
    N,
    E,
    S,
    W,
}

#[derive(Debug, PartialEq)]
enum Piece {
    SE,
    SW,
    NW,
    NE,
    NS,
    WE,
    Unknown,
    Obstruction,
}

impl Piece {
    fn from_char(c: char) -> Piece {
        match c {
            'F' => Piece::SE,
            '7' => Piece::SW,
            'L' => Piece::NE,
            'J' => Piece::NW,
            '-' => Piece::WE,
            '|' => Piece::NS,
            '.' => Piece::Unknown,
            '#' => Piece::Obstruction,
            _ => {
                panic!("Unexpected character: {c}");
            }
        }
    }
    #[allow(unused)]
    fn as_char(&self) -> char {
        match self {
            Piece::SE => 'F',
            Piece::SW => '7',
            Piece::NE => 'L',
            Piece::NW => 'J',
            Piece::WE => '-',
            Piece::NS => '|',
            Piece::Unknown => '.',
            Piece::Obstruction => '#',
        }
    }
    fn n(&self) -> bool {
        *self == Piece::NE || *self == Piece::NW || *self == Piece::NS
    }
    fn e(&self) -> bool {
        *self == Piece::NE || *self == Piece::SE || *self == Piece::WE
    }
    fn s(&self) -> bool {
        *self == Piece::SE || *self == Piece::SW || *self == Piece::NS
    }
    fn w(&self) -> bool {
        *self == Piece::NW || *self == Piece::SW || *self == Piece::WE
    }
}

fn parse(input: &str) -> Vec<Vec<Piece>> {
    input
        .split("\n")
        .filter(|row| !row.is_empty())
        .map(|row| row.chars().map(Piece::from_char).collect::<Vec<_>>())
        .collect::<Vec<_>>()
}

fn remove(list: &mut Vec<Direction>, item: Direction) {
    list.retain(|i| *i != item)
}

fn fill_in(input: &str) -> Vec<Vec<Piece>> {
    let mut board = parse(input);
    let shape = (board.len(), board[0].len());

    let mut changed = true;
    while changed {
        changed = false;

        for i in 0..shape.0 {
            for j in 0..shape.1 {
                if board[i][j] == Piece::Unknown {
                    let mut options = vec![Direction::N, Direction::E, Direction::S, Direction::W];
                    let mut certain = vec![];
                    if i == 0 || (board[i - 1][j] != Piece::Unknown && !board[i - 1][j].s()) {
                        remove(&mut options, Direction::N);
                    }
                    if i + 1 == shape.0
                        || (board[i + 1][j] != Piece::Unknown && !board[i + 1][j].n())
                    {
                        remove(&mut options, Direction::S);
                    }
                    if j == 0 || (board[i][j - 1] != Piece::Unknown && !board[i][j - 1].e()) {
                        remove(&mut options, Direction::W);
                    }
                    if j + 1 == shape.1
                        || (board[i][j + 1] != Piece::Unknown && !board[i][j + 1].w())
                    {
                        remove(&mut options, Direction::E);
                    }

                    if i > 0 && board[i - 1][j].s() {
                        certain.push(Direction::N);
                    }
                    if i + 1 < shape.0 && board[i + 1][j].n() {
                        certain.push(Direction::S);
                    }
                    if j > 0 && board[i][j - 1].e() {
                        certain.push(Direction::W);
                    }
                    if j + 1 < shape.1 && board[i][j + 1].w() {
                        certain.push(Direction::E);
                    }

                    for list in [options, certain] {
                        if list.len() == 2 {
                            changed = true;
                            board[i][j] = if list.contains(&Direction::N) {
                                if list.contains(&Direction::E) {
                                    Piece::NE
                                } else if list.contains(&Direction::S) {
                                    Piece::NS
                                } else {
                                    assert!(list.contains(&Direction::W));
                                    Piece::NW
                                }
                            } else if list.contains(&Direction::E) {
                                if list.contains(&Direction::S) {
                                    Piece::SE
                                } else {
                                    assert!(list.contains(&Direction::W));
                                    Piece::WE
                                }
                            } else {
                                assert!(list.contains(&Direction::S));
                                assert!(list.contains(&Direction::W));
                                Piece::SW
                            }
                        }
                    }
                }
            }
        }
    }
    board
}

fn solve(input: &str) -> usize {
    let board = fill_in(input);

    board.iter().enumerate().map(|(i, row)|
        row.iter().enumerate().filter(|(_, piece)| **piece != Piece::Unknown && **piece != Piece::Obstruction).map(|(j, piece)|
            match piece {
                Piece::NS => 2,
                Piece::WE => 3,
                Piece::SE => 5,
                Piece::SW => 7,
                Piece::NE => 11,
                Piece::NW => 13,
                _ => { panic!("Unexpected piece: {piece:?}"); },
            } * (1 + i + 1000 * j)
        ).sum::<usize>()
    ).sum()
}

fn main() {
    let input = fs::read_to_string("input").unwrap();
    println!("{}", solve(&input));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_test0() {
        let parsed = parse("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        for (fi, row) in parsed
            .iter()
            .zip(&["...#..", "......", "F...F.", "L..7..", "......", "...#.."])
        {
            for (fij, entry) in fi.iter().zip(row.chars()) {
                assert_eq!(*fij, Piece::from_char(entry));
            }
        }
    }
    #[test]
    fn part1_test1() {
        let filled = fill_in("...#..\n......\nF...F.\nL..7..\n......\n...#..");
        for (fi, row) in filled
            .iter()
            .zip(&["F-7#F7", "L.....", "F..JF.", "L..7..", "F.....", "L-J#LJ"])
        {
            println!();
            for (fij, entry) in fi.iter().zip(row.chars()) {
                println!("{fij:?} {entry}");
                assert_eq!(*fij, Piece::from_char(entry));
            }
        }
    }
    #[test]
    fn part1_test2() {
        assert_eq!(solve("F-7\n|#|\nL-J"), 50104);
    }
    #[test]
    fn part1_test3() {
        let filled = fill_in(
            "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........",
        );
        for row in &filled {
            for entry in row {
                print!("{}", entry.as_char());
            }
            println!();
        }
        for (fi, row) in filled.iter().zip(&[
            "F7F-.....7",
            "|||F..|L..",
            "..||FJL-..",
            "...LJF-..J",
            "L..7#L..-7",
            "F..JF-.F7|",
            "|F7#L..|||",
            "|||F...JLJ",
            "||||..---7",
            "LJLJL----J",
        ]) {
            for (fij, entry) in fi.iter().zip(row.chars()) {
                assert_eq!(*fij, Piece::from_char(entry));
            }
        }
    }
    #[test]
    fn part1_test4() {
        assert_eq!(
            solve(
                "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."
            ),
            1853455
        );
    }
}
