use std::fs;

#[derive(Debug, PartialEq)]
enum Direction {
    N,
    E,
    S,
    W,
}

#[derive(Debug, PartialEq, Copy, Clone)]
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

fn extend(path: &[(usize, usize)], next: (usize, usize)) -> Vec<(usize, usize)> {
    let mut out = vec![];
    for p in path {
        out.push(*p);
    }
    out.push(next);
    out
}

fn find_path(
    board: &[Vec<Piece>],
    ncells: usize,
    path: Vec<(usize, usize)>,
) -> Option<Vec<(usize, usize)>> {
    let last = &path[path.len() - 1];
    if path.len().is_multiple_of(1000) {
        println!("{} / {ncells} {last:?}", path.len());
    }

    if last.0 == 0
        && (last.1 + 1..board[0].len())
            .filter(|i| !path.contains(&(0, *i)) && board[0][*i] != Piece::Obstruction)
            .count()
            > 0
    {
        return None;
    }
    if last.1 == 0
        && (0..last.0)
            .filter(|i| !path.contains(&(*i, 0)) && board[*i][0] != Piece::Obstruction)
            .count()
            > 0
    {
        return None;
    }
    if last.0 + 1 == board.len()
        && (0..last.1)
            .filter(|i| {
                !path.contains(&(board.len() - 1, *i))
                    && board[board.len() - 1][*i] != Piece::Obstruction
            })
            .count()
            > 0
    {
        return None;
    }
    if last.1 + 1 == board[0].len()
        && (last.0..board.len())
            .filter(|i| {
                !path.contains(&(*i, board[0].len() - 1))
                    && board[*i][board[0].len() - 1] != Piece::Obstruction
            })
            .count()
            > 0
    {
        return None;
    }

    if path[..path.len() - 1].contains(&(last.0, last.1)) {
        return None;
    }

    if path.len() == ncells {
        return Some(path);
    }

    if board[last.0][last.1].s() && path[path.len() - 2] != (last.0 + 1, last.1) {
        return find_path(board, ncells, extend(&path, (last.0 + 1, last.1)));
    }
    if board[last.0][last.1].n() && last.0 > 0 && path[path.len() - 2] != (last.0 - 1, last.1) {
        return find_path(board, ncells, extend(&path, (last.0 - 1, last.1)));
    }
    if board[last.0][last.1].e() && path[path.len() - 2] != (last.0, last.1 + 1) {
        return find_path(board, ncells, extend(&path, (last.0, last.1 + 1)));
    }
    if board[last.0][last.1].w() && last.1 > 0 && path[path.len() - 2] != (last.0, last.1 - 1) {
        return find_path(board, ncells, extend(&path, (last.0, last.1 - 1)));
    }

    if last.0 > 0 && board[last.0 - 1][last.1].s() && path[path.len() - 2] != (last.0 - 1, last.1) {
        return find_path(board, ncells, extend(&path, (last.0 - 1, last.1)));
    }
    if last.0 + 1 < board.len()
        && board[last.0 + 1][last.1].n()
        && path[path.len() - 2] != (last.0 + 1, last.1)
    {
        return find_path(board, ncells, extend(&path, (last.0 + 1, last.1)));
    }
    if last.1 > 0 && board[last.0][last.1 - 1].e() && path[path.len() - 2] != (last.0, last.1 - 1) {
        return find_path(board, ncells, extend(&path, (last.0, last.1 - 1)));
    }
    if last.1 + 1 < board[0].len()
        && board[last.0][last.1 + 1].w()
        && path[path.len() - 2] != (last.0, last.1 + 1)
    {
        return find_path(board, ncells, extend(&path, (last.0, last.1 + 1)));
    }

    if last.0 > 0
        && !path.contains(&(last.0 - 1, last.1))
        && (board[last.0][last.1] == Piece::Unknown || board[last.0][last.1].n())
        && (board[last.0 - 1][last.1] == Piece::Unknown || board[last.0 - 1][last.1].s())
        && let Some(p) = find_path(board, ncells, extend(&path, (last.0 - 1, last.1)))
    {
        return Some(p);
    }
    if last.0 + 1 < board.len()
        && !path.contains(&(last.0 + 1, last.1))
        && (board[last.0][last.1] == Piece::Unknown || board[last.0][last.1].s())
        && (board[last.0 + 1][last.1] == Piece::Unknown || board[last.0 + 1][last.1].n())
        && let Some(p) = find_path(board, ncells, extend(&path, (last.0 + 1, last.1)))
    {
        return Some(p);
    }
    if last.1 > 0
        && !path.contains(&(last.0, last.1 - 1))
        && (board[last.0][last.1] == Piece::Unknown || board[last.0][last.1].w())
        && (board[last.0][last.1 - 1] == Piece::Unknown || board[last.0][last.1 - 1].e())
        && let Some(p) = find_path(board, ncells, extend(&path, (last.0, last.1 - 1)))
    {
        return Some(p);
    }
    if last.1 + 1 < board[0].len()
        && !path.contains(&(last.0, last.1 + 1))
        && (board[last.0][last.1] == Piece::Unknown || board[last.0][last.1].e())
        && (board[last.0][last.1 + 1] == Piece::Unknown || board[last.0][last.1 + 1].w())
        && let Some(p) = find_path(board, ncells, extend(&path, (last.0, last.1 + 1)))
    {
        return Some(p);
    }
    None
}

fn fill_in(board: &[Vec<Piece>]) -> Vec<Vec<Piece>> {
    let mut board = board.iter().map(|row| row.to_vec()).collect::<Vec<_>>();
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

    let path = find_path(
        &board,
        board
            .iter()
            .map(|row| row.iter().filter(|i| **i != Piece::Obstruction).count())
            .sum(),
        vec![(0, 0), (1, 0)],
    )
    .unwrap();

    for (i, pos) in path.iter().enumerate() {
        if board[pos.0][pos.1] == Piece::Unknown {
            let pre = if i == 0 {
                &path[path.len() - 1]
            } else {
                &path[i - 1]
            };
            let post = if i + 1 == path.len() {
                &path[0]
            } else {
                &path[i + 1]
            };
            board[pos.0][pos.1] = if pre.0 + 1 == pos.0 {
                if post.0 == pos.0 + 1 {
                    Piece::NS
                } else if post.1 + 1 == pos.1 {
                    Piece::NW
                } else {
                    assert_eq!(post.1, pos.1 + 1);
                    Piece::NE
                }
            } else if pre.0 == pos.0 + 1 {
                if post.0 + 1 == pos.0 {
                    Piece::NS
                } else if post.1 + 1 == pos.1 {
                    Piece::SW
                } else {
                    assert_eq!(post.1, pos.1 + 1);
                    Piece::SE
                }
            } else if pre.1 + 1 == pos.1 {
                if post.0 + 1 == pos.0 {
                    Piece::NW
                } else if post.0 == pos.0 + 1 {
                    Piece::SW
                } else {
                    assert_eq!(post.1, pos.1 + 1);
                    Piece::WE
                }
            } else {
                assert_eq!(pre.1, pos.1 + 1);
                if post.0 + 1 == pos.0 {
                    Piece::NE
                } else if post.0 == pos.0 + 1 {
                    Piece::SE
                } else {
                    assert_eq!(post.1 + 1, pos.1);
                    Piece::WE
                }
            };
        }
    }

    board
}

fn solve(input: &str) -> usize {
    let board = fill_in(&parse(input));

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
    fn part2_test0() {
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
    fn part2_test1() {
        let filled = fill_in(&parse("...#..\n......\nF...F.\nL..7..\n......\n...#.."));

        for (fi, row) in filled
            .iter()
            .zip(&["F-7#F7", "L7|FJ|", "FJLJFJ", "L7F7L7", "FJ|L7|", "L-J#LJ"])
        {
            println!();
            for (fij, entry) in fi.iter().zip(row.chars()) {
                println!("{fij:?} {entry}");
                assert_eq!(*fij, Piece::from_char(entry));
            }
        }
    }
    #[test]
    fn part2_test2() {
        assert_eq!(solve("F-7\n|#|\nL-J"), 50104);
    }
    #[test]
    fn part2_test3() {
        assert_eq!(
            solve(
                "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."
            ),
            2663193
        );
    }
}
