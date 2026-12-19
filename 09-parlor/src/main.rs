use core::fmt;
use std::collections::HashSet;
use std::time::Instant;

use eyre::eyre;
use ndarray::{Array2, ArrayRef2};
use petgraph::unionfind::UnionFind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn traces(&self) -> [ConnectingTrace; 3] {
        match self {
            Self::Up => [
                ConnectingTrace::Vertical,
                ConnectingTrace::TopLeft,
                ConnectingTrace::TopRight,
            ],
            Self::Down => [
                ConnectingTrace::Vertical,
                ConnectingTrace::BottomLeft,
                ConnectingTrace::BottomRight,
            ],
            Self::Left => [
                ConnectingTrace::Horizontal,
                ConnectingTrace::TopLeft,
                ConnectingTrace::BottomLeft,
            ],
            Self::Right => [
                ConnectingTrace::Horizontal,
                ConnectingTrace::TopRight,
                ConnectingTrace::BottomRight,
            ],
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum ConnectingTrace {
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy)]
enum Connection {
    Up,
    Down,
    Left,
    Right,
    Any,
}

impl PartialEq for Connection {
    fn eq(&self, other: &Self) -> bool {
        let any = core::mem::discriminant(&Connection::Any);
        let self_dis = core::mem::discriminant(self);
        let other_dis = core::mem::discriminant(other);
        self_dis == other_dis || self_dis == any || other_dis == any
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Trace {
    fn join_neighbors(
        &mut self,
        up: Option<Connection>,
        down: Option<Connection>,
        left: Option<Connection>,
        right: Option<Connection>,
    ) -> bool {
        if *self != Trace::Damaged {
            return false;
        }
        match (up, down, left, right) {
            (Some(_), Some(_), None, None) => {
                *self = Trace::Vertical;
                true
            }
            (Some(Connection::Down), Some(Connection::Up), _, _) => {
                *self = Trace::Vertical;
                true
            }
            (None, None, Some(_), Some(_)) => {
                *self = Trace::Horizontal;
                true
            }
            (_, _, Some(Connection::Right), Some(Connection::Left)) => {
                *self = Trace::Horizontal;
                true
            }
            (None, Some(_), None, Some(_)) => {
                *self = Trace::TopLeft;
                true
            }
            (_, Some(Connection::Up), _, Some(Connection::Left)) => {
                *self = Trace::TopLeft;
                true
            }
            (None, Some(_), Some(_), None) => {
                *self = Trace::TopRight;
                true
            }
            (_, Some(Connection::Up), Some(Connection::Right), _) => {
                *self = Trace::TopRight;
                true
            }
            (Some(_), None, None, Some(_)) => {
                *self = Trace::BottomLeft;
                true
            }
            (Some(Connection::Down), _, _, Some(Connection::Left)) => {
                *self = Trace::BottomLeft;
                true
            }
            (Some(_), None, Some(_), None) => {
                *self = Trace::BottomRight;
                true
            }
            (Some(Connection::Down), _, Some(Connection::Right), _) => {
                *self = Trace::BottomRight;
                true
            }
            _ => false,
        }
    }

    const fn is_connector(&self) -> bool {
        match self {
            Self::Obstruction => false,
            Self::Damaged => false,
            Self::Vertical => true,
            Self::Horizontal => true,
            Self::TopLeft => true,
            Self::TopRight => true,
            Self::BottomLeft => true,
            Self::BottomRight => true,
        }
    }
    const fn connects_up(&self) -> Option<Connection> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => Some(Connection::Any),
            Self::Vertical => Some(Connection::Up),
            Self::Horizontal => None,
            Self::TopLeft => None,
            Self::TopRight => None,
            Self::BottomLeft => Some(Connection::Up),
            Self::BottomRight => Some(Connection::Up),
        }
    }

    const fn connects_down(&self) -> Option<Connection> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => Some(Connection::Any),
            Self::Vertical => Some(Connection::Down),
            Self::Horizontal => None,
            Self::TopLeft => Some(Connection::Down),
            Self::TopRight => Some(Connection::Down),
            Self::BottomLeft => None,
            Self::BottomRight => None,
        }
    }

    const fn connects_left(&self) -> Option<Connection> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => Some(Connection::Any),
            Self::Vertical => None,
            Self::Horizontal => Some(Connection::Left),
            Self::TopLeft => None,
            Self::TopRight => Some(Connection::Left),
            Self::BottomLeft => None,
            Self::BottomRight => Some(Connection::Left),
        }
    }

    const fn connects_right(&self) -> Option<Connection> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => Some(Connection::Any),
            Self::Vertical => None,
            Self::Horizontal => Some(Connection::Right),
            Self::TopLeft => Some(Connection::Right),
            Self::TopRight => None,
            Self::BottomLeft => Some(Connection::Right),
            Self::BottomRight => None,
        }
    }

    const fn adjacent(&self) -> Option<[Connection; 2]> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => Some([Connection::Any, Connection::Any]),
            Self::Vertical => Some([Connection::Up, Connection::Down]),
            Self::Horizontal => Some([Connection::Left, Connection::Right]),
            Self::TopLeft => Some([Connection::Down, Connection::Right]),
            Self::TopRight => Some([Connection::Down, Connection::Left]),
            Self::BottomLeft => Some([Connection::Up, Connection::Right]),
            Self::BottomRight => Some([Connection::Up, Connection::Left]),
        }
    }

    fn cost(&self) -> usize {
        match self {
            Self::Obstruction => 0,
            Self::Damaged => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::TopLeft => 5,
            Self::TopRight => 7,
            Self::BottomLeft => 11,
            Self::BottomRight => 13,
        }
    }

    fn traverse(
        &self,
        point: &(usize, usize),
        from: Direction,
    ) -> Option<((usize, usize), Direction)> {
        let (y, x) = *point;
        match (self, from) {
            (Trace::Vertical, Direction::Down) => Some(((y + 1, x), Direction::Down)),
            (Trace::Vertical, Direction::Up) => Some(((y - 1, x), Direction::Up)),
            (Trace::Horizontal, Direction::Left) => Some(((y, x - 1), Direction::Left)),
            (Trace::Horizontal, Direction::Right) => {
                Some(((y, x + 1), Direction::Right))
            }
            (Trace::TopLeft, Direction::Up) => Some(((y, x + 1), Direction::Right)),
            (Trace::TopLeft, Direction::Left) => Some(((y + 1, x), Direction::Down)),
            (Trace::TopRight, Direction::Up) => Some(((y, x - 1), Direction::Left)),
            (Trace::TopRight, Direction::Right) => Some(((y + 1, x), Direction::Down)),
            (Trace::BottomLeft, Direction::Down) => {
                Some(((y, x + 1), Direction::Right))
            }
            (Trace::BottomLeft, Direction::Left) => Some(((y - 1, x), Direction::Up)),
            (Trace::BottomRight, Direction::Down) => {
                Some(((y, x - 1), Direction::Left))
            }
            (Trace::BottomRight, Direction::Right) => Some(((y - 1, x), Direction::Up)),
            _ => None,
        }
    }
}

impl From<ConnectingTrace> for Trace {
    fn from(value: ConnectingTrace) -> Self {
        match value {
            ConnectingTrace::Vertical => Trace::Vertical,
            ConnectingTrace::Horizontal => Trace::Horizontal,
            ConnectingTrace::TopLeft => Trace::TopLeft,
            ConnectingTrace::TopRight => Trace::TopRight,
            ConnectingTrace::BottomLeft => Trace::BottomLeft,
            ConnectingTrace::BottomRight => Trace::BottomRight,
        }
    }
}

impl TryFrom<char> for Trace {
    type Error = eyre::Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Trace::Obstruction),
            '.' => Ok(Trace::Damaged),
            '|' => Ok(Trace::Vertical),
            '-' => Ok(Trace::Horizontal),
            'F' => Ok(Trace::TopLeft),
            '7' => Ok(Trace::TopRight),
            'L' => Ok(Trace::BottomLeft),
            'J' => Ok(Trace::BottomRight),
            _ => Err(eyre!("unknown trace {value:?}")),
        }
    }
}

impl fmt::Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::TopLeft => 'F',
            Self::TopRight => '7',
            Self::BottomLeft => 'L',
            Self::BottomRight => 'J',
        };
        write!(f, "{c}")
    }
}

fn parse_file(input: &str) -> eyre::Result<Array2<Trace>> {
    let mut rows = 0usize;
    let mut cols = 0usize;
    let mut values = Vec::new();
    for line in input.lines() {
        rows += 1;
        let mut len = 0usize;
        for c in line.chars() {
            values.push(c.try_into()?);
            len += 1;
        }
        if rows == 1 {
            cols = len;
        } else if len != cols {
            return Err(eyre!("{rows}: line not of expected length {cols}"));
        }
    }
    Ok(Array2::from_shape_vec((rows, cols), values)?)
}

fn partial_repair_board(board: &mut ArrayRef2<Trace>) -> HashSet<(usize, usize)> {
    let last_row = board.nrows() - 1;
    let last_col = board.ncols() - 1;
    if last_row == 0 || last_col == 0 {
        return HashSet::new();
    }
    let mut damaged: HashSet<_> = board
        .indexed_iter()
        .filter_map(|(pos, v)| if *v == Trace::Damaged { Some(pos) } else { None })
        .collect();
    let mut last_len = 0usize;
    while last_len != damaged.len() {
        last_len = damaged.len();
        let mut queue = Vec::from_iter(damaged.iter().copied());
        while let Some((y, x)) = queue.pop() {
            let up = (y >= 1).then(|| board[(y - 1, x)].connects_down()).flatten();
            let down =
                (y < last_row).then(|| board[(y + 1, x)].connects_up()).flatten();
            let left = (x >= 1).then(|| board[(y, x - 1)].connects_right()).flatten();
            let right =
                (x < last_col).then(|| board[(y, x + 1)].connects_left()).flatten();
            // let up = (y >= 1).then(|| board[(y - 1, x)].adjacent().map(|c| c.iter().copied().find(|d| *d == Connection::Down))).flatten().flatten();
            // let down = (y < last_row).then(|| board[(y + 1, x)].adjacent().map(|c| c.iter().copied().find(|d| *d == Connection::Up))).flatten().flatten();
            // let left = (x >= 1).then(|| board[(y, x - 1)].adjacent().map(|c| c.iter().copied().find(|d| *d == Connection::Right))).flatten().flatten();
            // let right = (x < last_col).then(|| board[(y, x + 1)].adjacent().map(|c| c.iter().copied().find(|d| *d == Connection::Left))).flatten().flatten();
            if board[(y, x)].join_neighbors(up, down, left, right) {
                damaged.remove(&(y, x));
            }
        }
    }
    damaged
}

fn repair_board(board: &mut ArrayRef2<Trace>) {
    let ncols = board.ncols();
    let last_row = board.nrows() - 1;
    let last_col = board.ncols() - 1;
    let damaged = partial_repair_board(board);
    let mut union_find = UnionFind::new(board.len());
    for (pos, trace) in board.indexed_iter() {
        let (y, x) = pos;
        let id = pos.0 * ncols + pos.1;
        match trace {
            Trace::Obstruction => (),
            Trace::Damaged => (),
            Trace::Vertical => {
                if board[(y - 1, x)].is_connector() {
                    union_find.union(id, id - ncols);
                }
                if board[(y + 1, x)].is_connector() {
                    union_find.union(id, id + ncols);
                }
            },
            Trace::Horizontal => {
                if board[(y, x - 1)].is_connector() {
                    union_find.union(id, id - 1);
                }
                if board[(y, x + 1)].is_connector() {
                    union_find.union(id, id + 1);
                }
            },
            Trace::TopLeft => {
                if board[(y + 1, x)].is_connector() {
                    union_find.union(id, id + ncols);
                }
                if board[(y, x + 1)].is_connector() {
                    union_find.union(id, id + 1);
                }
            },
            Trace::TopRight => {
                if board[(y + 1, x)].is_connector() {
                    union_find.union(id, id + ncols);
                }
                if board[(y, x - 1)].is_connector() {
                    union_find.union(id, id - 1);
                }
            },
            Trace::BottomLeft => {
                if board[(y - 1, x)].is_connector() {
                    union_find.union(id, id - ncols);
                }
                if board[(y, x + 1)].is_connector() {
                    union_find.union(id, id + 1);
                }
            },
            Trace::BottomRight => {
                if board[(y - 1, x)].is_connector() {
                    union_find.union(id, id - ncols);
                }
                if board[(y, x - 1)].is_connector() {
                    union_find.union(id, id - 1);
                }
            },
        }
    }
    let needed =
        board.len() - board.iter().filter(|t| **t == Trace::Obstruction).count();
    let mut queue = Vec::new();
    let ((y, x), dir) =
        std::iter::successors(Some(((0usize, 0usize), Direction::Left)), |(p, d)| {
            board[*p].traverse(p, *d)
        })
        .last()
        .unwrap();
    union_find.union(0, y * ncols + x);
    let up = (y >= 1).then(|| board[(y - 1, x)].connects_down()).flatten().is_some();
    let down = (y < last_row).then(|| board[(y + 1, x)].connects_up()).flatten().is_some();
    let left = (x >= 1).then(|| board[(y, x - 1)].connects_right()).flatten().is_some();
    let right = (x < last_col).then(|| board[(y, x + 1)].connects_left()).flatten().is_some();
    println!("start: ({y}, {x}) going {dir:?} {up} {down} {left} {right}");
    match dir {
        Direction::Up => {
            if up {
                queue.push(((y, x), Some((Direction::Up, 0, Trace::Vertical, union_find.clone()))));
            }
            if right {
                queue.push(((y, x), Some((Direction::Up, 0, Trace::TopLeft, union_find.clone()))));
            }
            if left {
                queue.push(((y, x), Some((Direction::Up, 0, Trace::TopRight, union_find.clone()))));
            }
        },
        Direction::Down => {
            if down {
                queue.push(((y, x), Some((Direction::Down, 0, Trace::Vertical, union_find.clone()))));
            }
            if right {
                queue.push(((y, x), Some((Direction::Down, 0, Trace::BottomLeft, union_find.clone()))));
            }
            if left {
                queue.push(((y, x), Some((Direction::Down, 0, Trace::BottomRight, union_find.clone()))));
            }
        },
        Direction::Left => {
            if left {
                queue.push(((y, x), Some((Direction::Left, 0, Trace::Horizontal, union_find.clone()))));
            }
            if down {
                queue.push(((y, x), Some((Direction::Left, 0, Trace::TopLeft, union_find.clone()))));
            }
            if up {
                queue.push(((y, x), Some((Direction::Left, 0, Trace::BottomLeft, union_find.clone()))));
            }
        },
        Direction::Right => {
            if right {
                queue.push(((y, x), Some((Direction::Right, 0, Trace::Horizontal, union_find.clone()))));
            }
            if down {
                queue.push(((y, x), Some((Direction::Right, 0, Trace::TopRight, union_find.clone()))));
            }
            if up {
                queue.push(((y, x), Some((Direction::Right, 0, Trace::BottomRight, union_find.clone()))));
            }
        },
    }
    while let Some((pos, data)) = queue.pop() {
        //println!("entering {pos:?} {}", data.is_some());
        if data.is_none() {
            board[pos] = Trace::Damaged;
            continue;
        }
        let (y, x) = pos;
        let id = y * ncols + x;
        let (dir, placed, trace, mut union_find) = data.unwrap();
        let next = trace.traverse(&pos, dir).unwrap();
        let next_id = next.0.0 * ncols + next.0.1;
        if union_find.union(id, next_id) {
            //println!("{pos:?}: placing {trace:?} going {dir:?} with {} needing {needed} {}", placed + 1, queue.len());
            board[pos] = trace;
            queue.push((pos, None));
            let ((y, x), dir) = std::iter::successors(Some(next), |(p, d)| board[*p].traverse(p, *d)).last().unwrap();
            union_find.union(id, y * ncols + x);
            let up = (y >= 1).then(|| board[(y - 1, x)].connects_down()).flatten().is_some();
            let down = (y < last_row).then(|| board[(y + 1, x)].connects_up()).flatten().is_some();
            let left = (x >= 1).then(|| board[(y, x - 1)].connects_right()).flatten().is_some();
            let right = (x < last_col).then(|| board[(y, x + 1)].connects_left()).flatten().is_some();
            match dir {
                Direction::Up => {
                    if up {
                        queue.push(((y, x), Some((Direction::Up, placed + 1, Trace::Vertical, union_find.clone()))));
                    }
                    if right {
                        queue.push(((y, x), Some((Direction::Up, placed + 1, Trace::TopLeft, union_find.clone()))));
                    }
                    if left {
                        queue.push(((y, x), Some((Direction::Up, placed + 1, Trace::TopRight, union_find.clone()))));
                    }
                },
                Direction::Down => {
                    if down {
                        queue.push(((y, x), Some((Direction::Down, placed + 1, Trace::Vertical, union_find.clone()))));
                    }
                    if right {
                        queue.push(((y, x), Some((Direction::Down, placed + 1, Trace::BottomLeft, union_find.clone()))));
                    }
                    if left {
                        queue.push(((y, x), Some((Direction::Down, placed + 1, Trace::BottomRight, union_find.clone()))));
                    }
                },
                Direction::Left => {
                    if left {
                        queue.push(((y, x), Some((Direction::Left, placed + 1, Trace::Horizontal, union_find.clone()))));
                    }
                    if down {
                        queue.push(((y, x), Some((Direction::Left, placed + 1, Trace::TopLeft, union_find.clone()))));
                    }
                    if up {
                        queue.push(((y, x), Some((Direction::Left, placed + 1, Trace::BottomLeft, union_find.clone()))));
                    }
                },
                Direction::Right => {
                    if right {
                        queue.push(((y, x), Some((Direction::Right, placed + 1, Trace::Horizontal, union_find.clone()))));
                    }
                    if down {
                        queue.push(((y, x), Some((Direction::Right, placed + 1, Trace::TopRight, union_find.clone()))));
                    }
                    if up {
                        queue.push(((y, x), Some((Direction::Right, placed + 1, Trace::BottomRight, union_find.clone()))));
                    }
                },
            }
        } else if placed + 1 == damaged.len() {
            board[pos] = trace;
            let start = Some(((0, 0), Direction::Left));
            let cycle = std::iter::successors(start, |(p, d)| board[*p].traverse(p, *d)).nth(needed);
            if cycle == start {
                return;
            } else {
                board[pos] = Trace::Damaged;
            }

        } // else {
        //     println!("{pos:?}: {:?} and {:?}: {:?} already joined", board[pos], next.0, board[next.0]);
        // }
    }
    println!("gave up!");
}

fn board_cost(board: &ArrayRef2<Trace>) -> usize {
    board.indexed_iter().map(|((y, x), trace)| trace.cost() * (1 + y + 1000 * x)).sum()
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args
        .next()
        .ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let mut board = parse_file(&body)?;
    let mut first = board.clone();
    partial_repair_board(&mut first);
    println!("{}", board_cost(&first));
    repair_board(&mut board);
    println!("{board:#}");
    println!("{}", board_cost(&board));

    Ok(())
}
