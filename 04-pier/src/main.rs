use eyre::{eyre, Report};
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

fn find_shortest_seq(steps: &[Rainbow]) -> usize {
    let start = steps.iter().position(|v| *v != Rainbow::Unknown);
    if start.is_none() { // All '?'
        return 1;
    }
    let begin = start.unwrap();
    let end = steps.iter().rposition(|v| *v != Rainbow::Unknown).unwrap() + 1;
    let longest = end - begin;
    //println!("{begin} {end} {longest}");
    for n in 1..longest {
        let prefix = &steps[begin..(begin+n)];
        //let valid = prefix.iter().enumerate().all(|(i, v)| steps[begin..end].iter().skip(i).step_by(n).all(|r| v == r || *r == Rainbow::Unknown));
        let valid = prefix.iter().enumerate().all(|(i, v)| steps[begin..end].iter().skip(i + n).step_by(n).try_fold(*v, |acc, s| {
            if acc == Rainbow::Unknown && *s != Rainbow::Unknown {
                Some(*s)
            } else if acc == *s || *s == Rainbow::Unknown {
                Some(acc)
            } else {
                None
            }
        }).is_some());
        if valid {
            return n;
        }
    }
    longest
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let mut oneline = Vec::with_capacity(body.len());
    let mut sum = 0usize;
    for (lineno, line) in body.lines().enumerate() {
        let lineno = lineno + 1;
        let steps = match parse_line(line) {
            Ok((_, v)) => v,
            Err(e) => match e {
                nom::Err::Incomplete(_) => unreachable!(),
                nom::Err::Error(e) | nom::Err::Failure(e) => {
                    return Err(eyre!("{}:{}:{lineno} {e:?}", progname.display(), fname.display()));
                }
            }
        };
        let shortest = find_shortest_seq(&steps);
        //println!("{steps:?}: {shortest}");
        sum += shortest;
        oneline.extend(steps);
    }
    println!("{sum}");
    let shortest = find_shortest_seq(&oneline);
    println!("{shortest}");
    Ok(())
}
