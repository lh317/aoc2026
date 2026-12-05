use eyre::{eyre, Report};
use itertools::Itertools;
use nom::character::complete::one_of;
use nom::combinator::{all_consuming, map_res};
use nom::multi::many1;
use nom::{IResult, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Rainbow {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown
}

impl TryFrom<char> for Rainbow {
    type Error = Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Rainbow::Red),
            'o' => Ok(Rainbow::Orange),
            'y' => Ok(Rainbow::Yellow),
            'g' => Ok(Rainbow::Green),
            'b' => Ok(Rainbow::Blue),
            'v' => Ok(Rainbow::Violet),
            '?' => Ok(Rainbow::Unknown),
            v => Err(eyre!("unknown color: {v}")),
        }
    }
}

fn parse_step(input: &str) -> IResult<&str, Rainbow> {
    map_res(one_of("roygbv?"), |c| c.try_into()).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, Vec<Rainbow>> {
    all_consuming(many1(parse_step)).parse(input)
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    for (lineno, line) in body.lines().enumerate() {
        let lineno = lineno + 1;
        let steps = match parse_line(line) {
            Ok((_, v)) => v,
            Err(e) => match e {
                nom::Err::Incomplete(_) => unreachable!(),
                nom::Err::Err(e) | nom::Err::Failure(e) => {
                    return Err(eyre!("{}:{}: {e:?}, progname.display(), fname.display()"));
                }
            }
        };
    }
    Ok(())
}
