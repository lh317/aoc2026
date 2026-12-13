use std::collections::{HashMap, VecDeque};

use eyre::eyre;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, digit1, one_of};
use nom::combinator::opt;
use nom::sequence::terminated;
use nom::{IResult, Parser};
use z3::Solver;
use z3::ast::Real;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Point2D(i32, i32);

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    Fixed(Point2D),
    Relative(&'a str, Point2D),
    Between(&'a str, &'a str),
    Reference(&'a str),
}

fn parse_number(input: &str) -> IResult<&str, i32> {
    (opt(one_of("+-")), digit1).map_res(|(sign, s): (Option<char>, &str)| {
        s.parse::<i32>().map(|num| if let Some('-') = sign {
            -num
        } else {
            num
        })
    }).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, (&str, Instruction<'_>)> {
    alt((
        (
            terminated(alpha1, tag(" is at ")),
            terminated(parse_number, tag(",")),
            parse_number,
        ).map(|(loc, x, y): (&str, i32, i32)| (loc, Instruction::Fixed(Point2D(x, y)))),
        (
            terminated(alpha1, tag(" is ")),
            terminated(parse_number, tag(",")),
            terminated(parse_number, tag(" from ")),
            alpha1,
        ).map(|(loc, x, y, from): (&str, i32, i32, &str)| (loc, Instruction::Relative(from, Point2D(x, y)))),
        (
            terminated(alpha1, tag(" is between ")),
            terminated(alpha1, tag(" and ")),
            alpha1,
        ).map(|(loc, from, to): (&str, &str, &str)| (loc, Instruction::Between(from, to))),
    ))
    .parse(input)
}

type InstructionMap<'a> = HashMap<&'a str, Vec<Instruction<'a>>>;

fn parse_file(body: &str) -> eyre::Result<InstructionMap<'_>> {
    let mut result: InstructionMap<'_> = HashMap::new();
    for (lineno, line) in body.lines().enumerate() {
        let lineno = lineno + 1;
        let (name, instr) = match parse_line(line) {
            Ok((_, v)) => v,
            Err(e) => match e {
                nom::Err::Incomplete(_) => unreachable!(),
                nom::Err::Error(e) | nom::Err::Failure(e) => {
                    return Err(eyre!("{lineno}: parsing failure {e:?}"));
                }
            },
        };
        result.entry(name).or_default().push(instr);
        match instr {
            Instruction::Fixed(_) | Instruction::Reference(_) => (),
            Instruction::Relative(other, _) => {
                result.entry(other).or_default().push(Instruction::Reference(name));
            },
            Instruction::Between(first, second) => {
                result.entry(first).or_default().push(Instruction::Reference(name));
                result.entry(second).or_default().push(Instruction::Reference(name));
            },

        }
    }
    Ok(result)
}

fn make_vars(name: &str) -> (Real, Real) {
    let x = Real::new_const(format!("{name}_x"));
    let y = Real::new_const(format!("{name}_y"));
    (x, y)
}

fn solve(location: &str, instructions: &InstructionMap<'_>) -> Option<Point2D>
{
    let mut vars = HashMap::new();
    let mut queue = VecDeque::from_iter(instructions.keys().copied());
    while let Some(name) = queue.pop_front() {
        let v = instructions.get(name)?;
        vars.entry(name).or_insert_with(|| {
            for instr in v.iter() {
                match instr {
                    Instruction::Fixed(_) => (),
                    Instruction::Relative(other, _) | Instruction::Reference(other) => { queue.push_back(other); },
                    Instruction::Between(first, second) => {
                        queue.push_back(first);
                        queue.push_back(second);
                    },
                }
            }
            make_vars(name)
        });
    }
    let solver = Solver::new();
    for (name, (x, y)) in vars.iter() {
        let v = instructions.get(*name)?;
        for instr in v.iter() {
            match instr {
                Instruction::Fixed(p) => {
                    solver.assert(x.eq(Real::from_rational(p.0 as i64, 1)));
                    solver.assert(y.eq(Real::from_rational(p.1 as i64, 1)));
                    //println!{"{name} = {p:?}"};
                },
                Instruction::Relative(other, p) => {
                    let (other_x, other_y) = vars.get(*other)?;
                    solver.assert(x.eq(other_x + Real::from_rational(p.0 as i64, 1)));
                    solver.assert(y.eq(other_y + Real::from_rational(p.1 as i64, 1)));
                    //println!("{name} = {other} + {p:?}");
                },
                Instruction::Between(first, second) => {
                    let (first_x, first_y) = vars.get(*first)?;
                    let (second_x, second_y) = vars.get(*second)?;
                    solver.assert((x * Real::from_rational(2, 1)).eq(first_x + second_x));
                    solver.assert((y * Real::from_rational(2, 1)).eq(first_y + second_y));
                    //println!("{name} = {first} + ({second} - {first}) / 2");
                },
                Instruction::Reference(_) => (),
            }
        }
    }
    println!("{}", solver.get_assertions().len());
    let (x, y) = vars.get(location)?;
    solver.into_solutions((x, y), false).next().map(|(x , y)| {
        let x = x.approx_f64();
        let y = y.approx_f64();
        println!("{x:?}, {y:?}");
        Some(Point2D(x as i32, y as i32))
    })?
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args
        .next()
        .ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let instructions = parse_file(&body)?;
    let loc = solve("SHOVEL", &instructions);
    println!("{loc:?}");
    let loc = solve("X", &instructions);
    println!("{loc:?}");
    Ok(())
}
