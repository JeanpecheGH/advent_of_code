use nom::IResult;
use nom::bytes::complete::tag;
use nom::character::complete::alpha1;
use nom::sequence::preceded;
use std::str::FromStr;
use util::basic_parser::parse_usize;

use nom::Parser;

struct PasswordChallenge {
    seed: String,
    start: usize,
    length: usize,
}

impl PasswordChallenge {
    // Recursively find the char at any given position
    // We first find the step at which the char was copied
    // And we then find the original char it was copied from
    // If the original char was in the seed, we can return it
    fn char_at(&self, idx: usize) -> char {
        let seed_len: usize = self.seed.len();
        if idx < seed_len {
            self.seed.chars().nth(idx).unwrap()
        } else {
            // The number of chars of the string after n step is
            // nb_chars = <len of seed> + n*(n+1)/2
            // Find the step n at which we reach at least (idx+1) length
            // We need the next integer after the positive root to the equation  : n² + n - 2*(idx+1 - seed_len) = 0
            let n: usize = (((1f64 + 8f64 * (idx + 1 - seed_len) as f64).sqrt() - 1f64) / 2f64)
                .ceil() as usize;
            let nb_chars = seed_len + n * (n + 1) / 2;
            // At step n, we are copying n chars
            // starting at index (n-1)
            // and the last one is copied at index (nb_chars -1)
            // So char at idx is the same as the char at (n-1) + (nb_chars - 1) - idx
            let actual_pos: usize = (n - 1) + (nb_chars - 1) - idx;
            self.char_at(actual_pos)
        }
    }

    fn password_long(&self, add: usize) -> String {
        (0..self.length)
            // The nth char is at index (n-1)
            .map(|i| self.char_at(add + self.start + i - 1))
            .collect()
    }
}

impl FromStr for PasswordChallenge {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_seed(s: &str) -> IResult<&str, String> {
            let (s, seed) = preceded(tag("Seed: "), alpha1).parse(s)?;
            Ok((s, seed.to_string()))
        }

        fn parse_start(s: &str) -> IResult<&str, usize> {
            let (s, start) = preceded(tag("Password start: "), parse_usize).parse(s)?;
            Ok((s, start))
        }

        fn parse_length(s: &str) -> IResult<&str, usize> {
            let (s, length) = preceded(tag("Password length: "), parse_usize).parse(s)?;
            Ok((s, length))
        }
        let mut lines = s.lines();
        let seed: String = parse_seed(lines.next().unwrap()).unwrap().1;
        let start: usize = parse_start(lines.next().unwrap()).unwrap().1;
        let length: usize = parse_length(lines.next().unwrap()).unwrap().1;
        Ok(PasswordChallenge {
            seed,
            start,
            length,
        })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_08.txt").expect("Cannot open input file");
    let challenge: PasswordChallenge = s.parse().unwrap();
    println!(
        "Part1: The facility password is {}",
        challenge.password_long(0)
    );
    println!(
        "Part2: When following the security protocol, the password is actually {}",
        challenge.password_long(100_000_000_000_000)
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part_1() {
        let challenge: PasswordChallenge = EXAMPLE_1.parse().unwrap();
        assert_eq!(challenge.password_long(0), "dceacbed");
    }

    #[test]
    fn test_part_2() {
        let challenge: PasswordChallenge = EXAMPLE_1.parse().unwrap();
        assert_eq!(challenge.password_long(100_000_000_000_000), "edebcaac");
    }
}
