use eyre::eyre;
use ndarray::{s, Array2, ArrayRef2};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tile {
    #[default]
    Ground,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = TryFromCharTileError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Tree),
            '.' => Ok(Tile::Ground),
            c => Err(TryFromCharTileError(c))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TryFromCharTileError(char);

impl std::fmt::Display for TryFromCharTileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "tile should be '.' or '#', got {:?}", self.0)
    }
}

impl std::error::Error for TryFromCharTileError {}

fn parse_file(body: &str) -> eyre::Result<Array2<Tile>> {
    let mut rows = 0usize;
    let mut columns = 0usize;
    let mut values = Vec::new();
    for line in body.lines() {
        rows += 1;
        for c in line.chars() {
            values.push(c.try_into()?)
        }
        if rows == 1 {
            columns = line.len();
        } else if line.len() != columns {
            return Err(eyre!("{rows}: line not of expected length {columns}"));
        }
    }
    Ok(Array2::from_shape_vec((rows, columns), values)?)
}

fn count_squares(map: &ArrayRef2<Tile>) -> usize {
    let rows = map.nrows();
    let cols = map.ncols();
    map.indexed_iter().filter_map(|((y, x), value)| {
        if *value == Tile::Tree {
            let count = map.slice(s![y, (x+1)..]).indexed_iter().filter_map(|(offset, value)| {
                if *value == Tile::Tree {
                    let x1= offset + x + 1;
                    let down = offset + y + 1;
                    if down < cols && map[(down, x)] == Tile::Tree && map[(down, x1)] == Tile::Tree {
                        Some(1)
                    } else {
                        None
                    }
                } else {
                    None
                }
            }).sum::<usize>();
            Some(count)
        } else {
            None
        }
    }).sum()
}

fn count_rotated_squares(map: &ArrayRef2<Tile>) -> usize {
    let rows = map.nrows();
    let cols = map.ncols();
    map.indexed_iter().filter_map(|((y, x), value)| {
        if *value == Tile::Tree {
            Some(map.slice(s![y.., (x+1)..]).indexed_iter().filter_map(|((dy, dx), value)| {
                if *value == Tile::Tree {
                    let x1 = x + dx + 1;
                    let y1 = y + dy;
                    let down_y = y + dx + 1;
                    let down_x = x.checked_sub(dy);
                    let cross_y = y1 + dx + 1;
                    let cross_x = x1.checked_sub(dy);
                    let down = down_x.and_then(|x| if down_y < cols && map[(down_y, x)] == Tile::Tree {
                        Some(())
                    } else {
                        None
                    });
                    let cross = cross_x.and_then(|x| if cross_y < cols && map[(cross_y, x)] == Tile::Tree {
                        Some(())
                    } else {
                        None
                    });
                    down.and(cross).and(Some(1))
                } else {
                    None
                }
            }).sum::<usize>())
        } else {
            None
        }
    }).sum()
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let map = parse_file(&body)?;
    let squares = count_squares(&map);
    println!("{squares}");
    let rotated = count_rotated_squares(&map);
    println!("{rotated}");
    Ok(())
}
