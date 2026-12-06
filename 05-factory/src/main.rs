use std::collections::{VecDeque, HashSet};

use eyre::{eyre};
use itertools::Itertools;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{char, digit1, line_ending, space0};
use nom::combinator::{all_consuming, map_res};
use nom::multi::many1;
use nom::sequence::{delimited, preceded, terminated};
use nom::{IResult, Parser};

#[derive(Debug, Clone, Copy, Hash)]
enum Button {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Translate(u8, u8),
    ToOctal,
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    let inner = alt((
        map_res(preceded(char('*'), digit1), |s: &str| { s.parse::<u8>().map(Button::Multiply)}),
        map_res(preceded(char('/'), digit1), |s: &str| { s.parse::<u8>().map(Button::Divide)}),
        map_res((terminated(digit1, tag("->")), digit1), |(a, b): (&str, &str)| {
            a.parse::<u8>().and_then(|n| b.parse::<u8>().map(|o| Button::Translate(n, o)))
        }),
        map_res(digit1, |s: &str| { s.parse::<u8>().map(Button::Number)}),
        tag("oct").map(|_| Button::ToOctal),
        tag("bksp").map(|_| Button::Divide(10)),
    ));
    delimited(char('['), inner, char(']')).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, Vec<Button>> {
    all_consuming(terminated(many1(terminated(parse_button, space0)), line_ending)).parse(input)
}

fn sum_presses(buttons: &[Button]) -> usize {
    let mut times = HashSet::new();
    let digits: Vec<_> = buttons.iter().filter_map(|v| match *v {
        Button::Number(n) => Some(n as usize),
        Button::Translate(0, n) => Some(n as usize),
        _ => None,
    }).collect();
    // one press
    times.extend(digits.iter());
    for k in 1..3 {  // two or three presses
        for perm in (0..k).map(|_| buttons.iter().copied()).multi_cartesian_product() {
            //println!("{perm:?}");
            for digit in digits.iter() {
                let mut acc = *digit;
                for op in perm.iter() {
                    acc = match *op {
                        Button::Number(n) => acc * 10 + (n as usize),
                        Button::Multiply(n) => acc * (n as usize),
                        Button::Divide(n) => acc / (n as usize),
                        Button::ToOctal => {
                            let as_oct = format!("{acc:o}");
                            as_oct.parse::<usize>().unwrap()
                        },
                        Button::Translate(src, dst) => {
                            let s = acc.to_string();
                            let src = src.to_string();
                            let dst = dst.to_string();
                            let ans = s.replace(&src, &dst).parse::<usize>().unwrap();
                            //println!("{acc} -> {ans} from {src} -> {dst}");
                            ans
                        }
                    }
                }
                times.insert(acc);
            }
        }
    }
    //println!("{times:?}");
    times.iter().sum()
}

fn all_presses(buttons: &[Button]) -> usize {
    let mut times = HashSet::with_capacity(10000);
    let digits: Vec<_> = buttons.iter().filter_map(|v| match *v {
        Button::Number(n) => Some(n as usize),
        Button::Translate(0, n) => Some(n as usize),
        _ => None,
    }).collect();
    // one press
    times.extend(digits.iter());
    let mut queue = VecDeque::from_iter(digits.iter().copied());
    while let Some(acc) = queue.pop_front() {
        for button in buttons.iter() {
            let new = match *button {
                Button::Number(n) => acc * 10 + (n as usize),
                Button::Multiply(n) => acc * (n as usize),
                Button::Divide(n) => acc / (n as usize),
                Button::ToOctal => {
                    let as_oct = format!("{acc:o}");
                    as_oct.parse::<usize>().unwrap()
                },
                Button::Translate(src, dst) => {
                    let s = acc.to_string();
                    let src = src.to_string();
                    let dst = dst.to_string();
                    let ans = s.replace(&src, &dst).parse::<usize>().unwrap();
                    //println!("{acc} -> {ans} from {src} -> {dst}");
                    ans
                }
            };
            if new < 10000 && times.insert(new) {
                queue.push_back(new);
            }
        }
    }
    times.iter().sum()
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let buttons = match parse_line(&body) {
        Ok((_, v)) => v,
        Err(e) => match e {
            nom::Err::Incomplete(_) => unreachable!(),
            nom::Err::Error(e) | nom::Err::Failure(e) => {
                return Err(eyre!("{}:{}: {e:?}", progname.display(), fname.display()));
            }
        },
    };
    println!("{}", sum_presses(&buttons));
    println!("{}", all_presses(&buttons));
    Ok(())
}
