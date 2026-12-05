use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::anychar;
use nom::character::complete::char;
use nom::sequence::{delimited, separated_pair};
use std::collections::HashSet;
use std::str::FromStr;
use util::basic_parser::parse_usize;

use nom::Parser;

#[derive(Clone, Debug)]
enum Button {
    Appends(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Octal,
    Backspace,
}

impl Button {
    fn push(&self, value: usize) -> usize {
        match (self, value) {
            (Button::Appends(x), 0) => *x,
            (Button::Appends(x), v) => *x + v * 10,
            (Button::Multiply(x), v) => *x * v,
            (Button::Divide(x), v) => v / (*x),
            (Button::Replace(a, b), v) => {
                let s: String = format!("{v}");
                let s = s.replace(a, b);
                s.parse().unwrap()
            }
            (Button::Octal, v) => {
                let s: String = format!("{v:o}");
                s.parse().unwrap()
            }
            (Button::Backspace, v) => v / 10,
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_append(s: &str) -> IResult<&str, Button> {
            let (s, v) = delimited(char('['), parse_usize, char(']')).parse(s)?;
            Ok((s, Button::Appends(v)))
        }

        fn parse_multiply(s: &str) -> IResult<&str, Button> {
            let (s, v) = delimited(tag("[*"), parse_usize, char(']')).parse(s)?;
            Ok((s, Button::Multiply(v)))
        }

        fn parse_divide(s: &str) -> IResult<&str, Button> {
            let (s, v) = delimited(tag("[/"), parse_usize, char(']')).parse(s)?;
            Ok((s, Button::Divide(v)))
        }

        fn parse_replace(s: &str) -> IResult<&str, Button> {
            let (s, (a, b)) = delimited(
                char('['),
                separated_pair(anychar, tag("->"), anychar),
                char(']'),
            )
            .parse(s)?;

            let a: String = a.into();
            let b: String = b.into();
            Ok((s, Button::Replace(a, b)))
        }

        fn parse_octal(s: &str) -> IResult<&str, Button> {
            let (s, _) = tag("[oct]").parse(s)?;
            Ok((s, Button::Octal))
        }

        fn parse_backspace(s: &str) -> IResult<&str, Button> {
            let (s, _) = tag("[bksp]").parse(s)?;
            Ok((s, Button::Backspace))
        }

        fn parse_button(s: &str) -> IResult<&str, Button> {
            let (s, button) = alt((
                parse_append,
                parse_multiply,
                parse_divide,
                parse_replace,
                parse_octal,
                parse_backspace,
            ))
            .parse(s)?;
            Ok((s, button))
        }

        Ok(parse_button(s).unwrap().1)
    }
}

struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn reach_in(&self, nb_presses: usize) -> usize {
        let mut reached: HashSet<usize> = HashSet::from([0]);
        for _ in 0..nb_presses {
            reached = reached
                .iter()
                .flat_map(|n| self.buttons.iter().map(|b| b.push(*n)))
                .collect();
        }

        reached.iter().sum()
    }

    fn all_reached_numbers(&self) -> usize {
        let mut reached: HashSet<usize> = HashSet::from([0]);
        loop {
            let new_reached: HashSet<usize> = reached
                .iter()
                .flat_map(|n| {
                    self.buttons.iter().filter_map(|b| {
                        let v: usize = b.push(*n);
                        if v < 10000 { Some(v) } else { None }
                    })
                })
                .collect();
            if reached == new_reached {
                break;
            }
            reached = new_reached;
        }

        reached.iter().sum()
    }
}

impl FromStr for Microwave {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let buttons: Vec<Button> = s
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .map(|block| block.parse().unwrap())
            .collect();
        Ok(Microwave { buttons })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_05.txt").expect("Cannot open input file");
    let microwave: Microwave = s.parse().unwrap();
    println!(
        "Part1: The numbers reachable with 3 buttons hit sum up to {}",
        microwave.reach_in(3)
    );
    println!(
        "Part2: All the reachable numbers sum up to {}",
        microwave.all_reached_numbers()
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_part_1() {
        let microwave: Microwave = EXAMPLE_1.parse().unwrap();
        assert_eq!(microwave.reach_in(3), 4268);
    }

    #[test]
    fn test_part_2() {
        let microwave: Microwave = EXAMPLE_1.parse().unwrap();
        assert_eq!(microwave.all_reached_numbers(), 35332647);
    }
}
