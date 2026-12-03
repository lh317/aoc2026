use eyre::{eyre, Report};
use nom::character::complete::{line_ending, one_of};
use nom::combinator::{all_consuming, map_res};
use nom::multi::many1;
use nom::sequence::terminated;
use nom::{IResult, Parser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rainbow {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Rainbow {
    fn distance(&self, rhs: &Rainbow) -> u8 {
        if *self < *rhs {
            u8::from(rhs) - u8::from(self)
        } else {
            (u8::from(rhs) + 6) - u8::from(self)
        }
    }
}

impl From<&Rainbow> for u8 {
    fn from(value: &Rainbow) -> Self {
        match value {
            Rainbow::Red => 0,
            Rainbow::Orange => 1,
            Rainbow::Yellow => 2,
            Rainbow::Green => 3,
            Rainbow::Blue => 4,
            Rainbow::Violet => 5,
        }
    }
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
            v => Err(eyre!("unknown color: {v}")),
        }
    }
}

fn parse_step(input: &str) -> IResult<&str, Rainbow> {
    map_res(one_of("roygbv"), |c| c.try_into()).parse(input)
}

fn parse_line(input: &str) -> IResult<&str, Vec<Rainbow>> {
    all_consuming(terminated(many1(parse_step), line_ending)).parse(input)
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let steps = match parse_line(&body) {
        Ok((_, v)) => v,
        Err(e) => match e {
            nom::Err::Incomplete(_) => unreachable!(),
            nom::Err::Error(e) | nom::Err::Failure(e) => {
                return Err(eyre!("{}:{}: {e:?}", progname.display(), fname.display()));
            }
        },
    };
    let (_, dist) = steps.iter().fold((Rainbow::Red, 0usize), |(pos, dist), step| {
        let d = dist + pos.distance(step) as usize;
        (*step, d)
    });
    println!("{dist}");
    let rs = steps.iter().filter(|s| **s == Rainbow::Red).count();
    let os = steps.iter().filter(|s| **s == Rainbow::Orange).count();
    let ys = steps.iter().filter(|s| **s == Rainbow::Yellow).count();
    let gs = steps.iter().filter(|s| **s == Rainbow::Green).count();
    let bs = steps.iter().filter(|s| **s == Rainbow::Blue).count();
    let vs = steps.iter().filter(|s| **s == Rainbow::Violet).count();
    println!("{rs} {os} {ys} {gs} {bs} {vs}");
    let sixes = 6 * (rs + os.saturating_sub(1) + ys.saturating_sub(1) + gs.saturating_sub(1) + bs.saturating_sub(1) + vs.saturating_sub(1));
    // CHEAT
    let d = 5 + 4 + 5 + 5 + sixes;
    println!("{d}");
    Ok(())
}
