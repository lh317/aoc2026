use eyre::{OptionExt, eyre};

#[derive(Debug, Clone)]
struct PasswordGenerator {
    seed: Box<str>,
    start: u32,
    length: u32,
}

impl PasswordGenerator {
    fn password(&self) -> String {
        let mut buffer = String::from(self.seed.as_ref());
        let start = (self.start as usize) - 1;
        let needed = start + (self.length as usize);
        let mut i = 0;
        while buffer.len() < needed {
            let end = (i * 2) + 1;
            let temp: String = buffer[i..end].chars().rev().collect();
            buffer.push_str(&temp);
            i += 1;
        }
        String::from(&buffer[start..needed])
    }

    fn offset_password(&self, offset: usize) -> String {
        let mut output = String::with_capacity(self.length as usize);
        let start = (self.start as usize) - 1 + offset;
        for index in 0..(self.length as usize) {
            let mut pos = start + index;
            let mut step = 1;
            while pos >= self.seed.len() {
                // the current string length is step * (step + 1) / 2;
                while step * (step + 1) / 2 <= pos - self.seed.len() {
                    step += 1;
                }
                // can jump one step too far
                while step > 1 && step * (step - 1) / 2 > pos - self.seed.len() {
                    step -= 1;
                }
                // Find position within the block.
                let in_block = (pos - self.seed.len()) - step * (step - 1) / 2;
                // Reverse the position since the string gets reversed
                pos = 2 * step - 2 - in_block;
            }
            output.push(self.seed.chars().nth(pos).unwrap());
        }
        output
    }
}

fn parse_file(input: &str) -> eyre::Result<PasswordGenerator> {
    let mut lines = input.lines();
    // seed
    let seed_line = lines.next().ok_or_eyre("1: seed line missing")?;
    let seed_str = seed_line.split_once(':').map(|(_, s)| s.trim()).ok_or_eyre("1: could not find seed")?;
    let seed = Box::from(seed_str);
    // start
    let start_line = lines.next().ok_or_eyre("2: start line missing")?;
    let start = start_line.split_once(':').ok_or_eyre("2: could not find start").and_then(|(_, s)| Ok(s.trim().parse::<u32>()?))?;
    // length
    let length_line = lines.next().ok_or_eyre("3: length line missing")?;
    let length = length_line.split_once(':').ok_or_eyre("3: could not find length").and_then(|(_, s)| Ok(s.trim().parse::<u32>()?))?;
    Ok(PasswordGenerator { seed, start, length })
}

fn main() -> eyre::Result<()> {
    let mut args = std::env::args_os();
    let progname = args.next().expect("argv[0] should be available");
    let fname = args.next().ok_or_else(|| eyre!("{}: filename was not provided", progname.display()))?;
    let body = std::fs::read_to_string(&fname)?;
    let generator = parse_file(&body)?;
    println!("{}", generator.password());
    println!("{}", generator.offset_password(0));
    println!("{}", generator.offset_password(100_000_000_000_000));
    Ok(())
}
