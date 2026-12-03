use std::collections::HashMap;

use eyre::eyre;
use itertools::Itertools;
use nom::character::complete::digit1;
use nom::combinator::{all_consuming, map_res};
use nom::{IResult, Parser};

fn parse_line<'i>(input: &'i str) -> IResult<&'i str, usize> {
    all_consuming(map_res(digit1, |s: &'i str| s.parse::<usize>())).parse(input)
}

#[derive(Debug)]
struct CountError<'a> {
    lineno: usize,
    line: &'a str,
}

fn count_ids<'i>(iter: impl IntoIterator<Item=&'i str>) -> Result<HashMap<usize, usize>, CountError<'i>> {
    let mut result = HashMap::new();
    for (lineno, line) in iter.into_iter().enumerate() {
        let lineno = lineno + 1;
        let id = match parse_line(line) {
            Ok((_, v)) => v,
            Err(e) => match e {
                nom::Err::Incomplete(_) => unreachable!(),
                nom::Err::Error(e) | nom::Err::Failure(e) => {
                    let error = CountError { lineno, line: e.input };
                    return Err(error)
                }
            }
        };
        *result.entry(id).or_default() += 1;
    }
    Ok(result)
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let counts = count_ids(body.lines()).map_err(|e| {
        let message = format!("{}:{}:{}: parsing failed: {:?}", progname.display(), fname.display(), e.lineno, e.line);
        eyre::Report::msg(message)
    })?;
    let largest: Vec<_> = counts.iter().map(|(k, v)| (v, k)).k_largest_relaxed(3).map(|(_, k)| k).collect();
    println!("{}", largest.iter().copied().product::<usize>());
    let smallest: Vec<_> = counts.iter().map(|(k, v)| (v, k)).k_smallest_relaxed(3).map(|(_, k)| k).collect();
    println!("{}", smallest.iter().copied().product::<usize>());
    Ok(())
}
