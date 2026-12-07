use std::collections::{HashSet, HashMap, VecDeque};

use eyre::{eyre, Result};
use ndarray::{Array2, Axis};
use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::combinator::all_consuming;
use nom::multi::separated_list1;
use nom::sequence::terminated;
use nom::{IResult, Parser};

fn parse_line(input: &str) -> IResult<&str, (u32, Vec<u32>)> {
    all_consuming((
        terminated(digit1.map_res(|s: &str| s.parse::<u32>()), tag("-")),
        separated_list1(tag(","), digit1.map_res(|s: &str| s.parse::<u32>())),
    ))
    .parse(input)
}

fn build_edges(input: &str) -> Result<HashMap<u32, Vec<u32>>> {
    let mut result: HashMap<u32, Vec<u32>> = HashMap::new();
    for (lineno, line) in input.lines().enumerate() {
        let lineno = lineno + 1;
        let (start, ends) = match parse_line(line) {
            Ok((_, v)) => v,
            Err(e) => match e {
                nom::Err::Incomplete(_) => unreachable!(),
                nom::Err::Error(e) | nom::Err::Failure(e) => {
                    return Err(eyre!("{lineno}: {e:?}"));
                },
            },
        };
        result.entry(start).or_default().extend(ends.iter());
        for end in ends.iter() {
            result.entry(*end).or_default().push(start);
        }
    }
    Ok(result)
}

fn build_grid(edges: &HashMap<u32, Vec<u32>>) -> Result<Array2<u32>> {
    let dim = edges.len().isqrt();
    let mut grid: Array2<u32> = Array2::zeros((dim, dim));
    let mut corners: Vec<_> = edges.iter().filter(|(_, v)| v.len() == 2).collect();
    corners.sort();
    let corner = corners[0];
    grid[(0, 0)] = *corner.0;
    // top edge
    let mut x = 1;
    let mut current = edges.get_key_value(&corner.1[0]);
    while let Some((id, adjacent)) = current {
        grid[(0, x)] = *id;
        current = if adjacent.len() == 3 {
            adjacent.iter().find_map(|k| if *k != grid[(0, x - 1)] {
                edges.get_key_value(k).and_then(|(id, a)| if a.len() < 4 {
                    Some((id, a))
                } else {
                    None
                })
            } else {
                None
            })
        } else {
            None
        };
        x += 1;
    }
    if x != dim {
        return Err(eyre!("failed to place top row, stopped at {x}"));
    }
    // left edge
    let mut y = 1;
    current = edges.get_key_value(&corner.1[1]);
    while let Some((id, adjacent)) = current {
        grid[(y, 0)] = *id;
        current = if adjacent.len() == 3 {
            adjacent.iter().find_map(|k| if *k != grid[(y-1, 0)] {
                edges.get_key_value(k).and_then(|(id, a)| if a.len() < 4 {
                    Some((id, a))
                } else {
                    None
                })
            } else {
                None
            })
        } else {
            None
        };
        y += 1;
    }
    if y != dim {
        return Err(eyre!("failed to place left column, stopped at {y}"));
    }
    // fill
    for y in 1..dim {
        for x in 1..dim {
            let above = grid[(y-1, x)];
            let left = grid[(y, x-1)];
            let diag = grid[(y-1, x-1)];
            let above_edges = edges.get(&above).unwrap();
            let left_edges = edges.get(&left).unwrap();
            let intersections: Vec<_> = above_edges.iter().filter(|e| **e != diag && left_edges.contains(e)).collect();
            if intersections.len() != 1 {
                return Err(eyre!("({y}, {x}): bad intersections {intersections:?}"));
            }
            grid[(y, x)] = *intersections[0];
        }
    }
    Ok(grid)
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args
        .next()
        .ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let edges = build_edges(&body)?;
    //println!("{edges:?}");
    let grid = build_grid(&edges)?;
    println!("{}", grid[(grid.nrows()/2, grid.ncols()/2)]);
    //println!("{grid:?}");
    let mut view = grid.view();//.reversed_axes();
    //Cheat, don't care.
    view.invert_axis(Axis(1));
    view.invert_axis(Axis(0));
    view = view.reversed_axes();

    for (pos, v) in view.indexed_iter() {
        if *v >= 1 && *v <= 3 || *v == 2026 {
            println!("{v}: {pos:?}");
        }
    }
    Ok(())
}
