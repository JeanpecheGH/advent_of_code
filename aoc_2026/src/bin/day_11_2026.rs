use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::{anychar, char};
use nom::combinator::opt;
use nom::sequence::{preceded, separated_pair};
use std::collections::VecDeque;
use std::str::FromStr;
use util::basic_parser::parse_isize;

use nom::Parser;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum SoftwareCondition {
    Greater(isize),
    Lower(isize),
}

impl SoftwareCondition {
    fn parse_condition(s: &str) -> IResult<&str, SoftwareCondition> {
        let (s, (comp, value)) = preceded(
            tag(" if acc "),
            separated_pair(anychar, char(' '), parse_isize),
        )
        .parse(s)?;
        if comp == '>' {
            Ok((s, SoftwareCondition::Greater(value)))
        } else {
            Ok((s, SoftwareCondition::Lower(value)))
        }
    }

    fn apply(&self, acc: isize) -> bool {
        match self {
            SoftwareCondition::Greater(value) => acc > *value,
            SoftwareCondition::Lower(value) => acc < *value,
        }
    }

    // Returns up to 2 ranges
    // The left one validates the condition,
    // The right one does not
    fn apply_range(&self, range: Range) -> (Option<Range>, Option<Range>) {
        match self {
            SoftwareCondition::Greater(value) => {
                if range.is_lower(*value) {
                    (None, Some(range))
                } else if range.is_higher(*value) {
                    (Some(range), None)
                } else {
                    let (left, right) = range.split_at(*value, false);
                    (
                        Some(right).filter(|r| r.is_valid()),
                        Some(left).filter(|r| r.is_valid()),
                    )
                }
            }
            SoftwareCondition::Lower(value) => {
                if range.is_lower(*value) {
                    (Some(range), None)
                } else if range.is_higher(*value) {
                    (None, Some(range))
                } else {
                    let (left, right) = range.split_at(*value, true);
                    (
                        Some(left).filter(|r| r.is_valid()),
                        Some(right).filter(|r| r.is_valid()),
                    )
                }
            }
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum SoftwareInstruction {
    Add(isize, Option<SoftwareCondition>),
    Sub(isize, Option<SoftwareCondition>),
}

impl SoftwareInstruction {
    fn apply(&self, acc: isize) -> isize {
        match self {
            SoftwareInstruction::Add(a, Some(cond)) => {
                if cond.apply(acc) {
                    acc + a
                } else {
                    acc
                }
            }
            SoftwareInstruction::Add(a, None) => acc + a,
            SoftwareInstruction::Sub(a, Some(cond)) => {
                if cond.apply(acc) {
                    a - acc
                } else {
                    acc
                }
            }
            SoftwareInstruction::Sub(a, None) => a - acc,
        }
    }

    fn apply_range(&self, range: Range) -> Vec<Range> {
        match self {
            SoftwareInstruction::Add(a, Some(cond)) => {
                let mut v: Vec<Range> = Vec::new();
                let (left, right) = cond.apply_range(range);
                if let Some(mut l) = left {
                    l.add(*a);
                    v.push(l);
                };
                if let Some(r) = right {
                    v.push(r);
                };
                v
            }
            SoftwareInstruction::Add(a, None) => {
                let mut new_range: Range = range;
                new_range.add(*a);
                vec![new_range]
            }
            SoftwareInstruction::Sub(a, Some(cond)) => {
                let mut v: Vec<Range> = Vec::new();
                let (left, right) = cond.apply_range(range);
                if let Some(mut l) = left {
                    l.sub(*a);
                    v.push(l);
                };
                if let Some(r) = right {
                    v.push(r);
                };
                v
            }
            SoftwareInstruction::Sub(a, None) => {
                let mut new_range: Range = range;
                new_range.sub(*a);
                vec![new_range]
            }
        }
    }
}

impl FromStr for SoftwareInstruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_add(s: &str) -> IResult<&str, SoftwareInstruction> {
            let (s, (value, cond)) = preceded(
                tag("acc = acc + "),
                (parse_isize, opt(SoftwareCondition::parse_condition)),
            )
            .parse(s)?;
            Ok((s, SoftwareInstruction::Add(value, cond)))
        }

        fn parse_sub(s: &str) -> IResult<&str, SoftwareInstruction> {
            let (s, (value, cond)) = preceded(
                tag("acc = "),
                separated_pair(
                    parse_isize,
                    tag(" - acc"),
                    opt(SoftwareCondition::parse_condition),
                ),
            )
            .parse(s)?;
            Ok((s, SoftwareInstruction::Sub(value, cond)))
        }

        fn parse_instruction(s: &str) -> IResult<&str, SoftwareInstruction> {
            let (s, instr) = alt((parse_add, parse_sub)).parse(s)?;
            Ok((s, instr))
        }

        Ok(parse_instruction(s).unwrap().1)
    }
}

#[derive(Copy, Clone, Debug)]
struct Range {
    start: isize,
    end: isize,
    nb: usize,
}

impl Range {
    fn new() -> Self {
        Range {
            start: isize::MIN,
            end: isize::MAX,
            nb: 1,
        }
    }

    fn from(start: isize, end: isize, nb: usize) -> Self {
        Range { start, end, nb }
    }

    fn is_valid(&self) -> bool {
        self.start <= self.end
    }

    fn add(&mut self, a: isize) {
        self.start = self.start.saturating_add(a);
        self.end = self.end.saturating_add(a);
    }

    fn sub(&mut self, a: isize) {
        let start: isize = a.saturating_sub(self.end);
        let end: isize = a.saturating_sub(self.start);
        self.start = start;
        self.end = end;
    }

    fn contains(&self, x: isize) -> bool {
        x >= self.start && x <= self.end
    }

    fn is_lower(&self, x: isize) -> bool {
        x > self.end
    }

    fn is_higher(&self, x: isize) -> bool {
        x < self.start
    }

    fn is_smaller(&self, other: Range) -> bool {
        self.end < other.start
    }

    fn is_greater(&self, other: Range) -> bool {
        self.start > other.end
    }

    // Returns None if it does not intersect
    // And up to 3 subparts depending on the type of intersection
    // The right part is only Some if self as the greater end
    fn intersection(&self, other: Range) -> Vec<Range> {
        match (
            self.contains(other.start),
            self.contains(other.end),
            other.contains(self.start),
            other.contains(self.end),
        ) {
            // self includes other
            (true, true, false, false) => {
                let left: Range = Range::from(self.start, other.start - 1, self.nb);
                let mid: Range = Range::from(other.start, other.end, self.nb + other.nb);
                let right: Range = Range::from(other.end + 1, self.end, self.nb);
                vec![left, mid, right]
            }
            // other includes self
            (false, false, true, true) => {
                let left: Range = Range::from(other.start, self.start - 1, other.nb);
                let mid: Range = Range::from(self.start, self.end, self.nb + other.nb);
                let right: Range = Range::from(self.end + 1, other.end, other.nb);
                vec![left, mid, right]
            }
            // Intersects to the right
            (false, true, true, false) => {
                let left: Range = Range::from(other.start, self.start - 1, other.nb);
                let mid: Range = Range::from(self.start, other.end, self.nb + other.nb);
                let right: Range = Range::from(other.end + 1, self.end, self.nb);
                vec![left, mid, right]
            }
            // Intersects to the left
            (true, false, false, true) => {
                let left: Range = Range::from(self.start, other.start - 1, self.nb);
                let mid: Range = Range::from(other.start, self.end, self.nb + other.nb);
                let right: Range = Range::from(self.end + 1, other.end, other.nb);
                vec![left, mid, right]
            }
            // Should not happen
            _ => {
                if self.start == other.start && self.end == other.end {
                    let all: Range = Range::from(self.start, self.end, self.nb + other.nb);
                    vec![all]
                } else if self.start == other.start {
                    if self.end > other.end {
                        let mid: Range = Range::from(self.start, other.end, self.nb + other.nb);
                        let right: Range = Range::from(other.end + 1, self.end, self.nb);
                        vec![mid, right]
                    } else {
                        let mid: Range = Range::from(self.start, self.end, self.nb + other.nb);
                        let right: Range = Range::from(self.end + 1, other.end, other.nb);
                        vec![mid, right]
                    }
                } else if self.end == other.end {
                    if self.start < other.start {
                        let left: Range = Range::from(self.start, other.start - 1, self.nb);
                        let mid: Range = Range::from(other.start, self.end, self.nb + other.nb);
                        vec![left, mid]
                    } else {
                        let left: Range = Range::from(other.start, self.start - 1, other.nb);
                        let mid: Range = Range::from(self.start, self.end, self.nb + other.nb);
                        vec![left, mid]
                    }
                } else {
                    panic!("You should not intersect")
                }
            }
        }
    }

    fn split_at(&self, x: isize, lower: bool) -> (Range, Range) {
        let limit = x - lower as isize;
        (
            Range::from(self.start, limit, self.nb),
            Range::from(limit + 1, self.end, self.nb),
        )
    }
}

struct LogisticSoftware {
    instructions: Vec<SoftwareInstruction>,
}

impl LogisticSoftware {
    fn location_id(&self, item: isize) -> isize {
        let mut acc: isize = item;
        for i in &self.instructions {
            acc = i.apply(acc);
        }
        acc
    }

    fn nb_items(&self, id: isize) -> usize {
        let mut ranges: Vec<Range> = vec![Range::new()];
        for i in &self.instructions {
            // Apply the instruction to all range
            let mut new_ranges: VecDeque<Range> =
                ranges.iter().flat_map(|&r| i.apply_range(r)).collect();
            // Sort all the ranges, hande intersections
            let mut sorted_ranges: VecDeque<Range> = VecDeque::new();
            while let Some(r) = new_ranges.pop_front() {
                let mut current_range: Range = r;
                let mut inserted: bool = false;
                let mut temp_ranges: VecDeque<Range> = VecDeque::new();
                while let Some(other) = sorted_ranges.pop_front() {
                    if current_range.is_smaller(other) {
                        // We found the right spot, push both ranges and finish
                        temp_ranges.push_back(current_range);
                        temp_ranges.push_back(other);
                        inserted = true;
                        break;
                    }
                    if current_range.is_greater(other) {
                        // Not the right spot and no intersection skip to the next "other" range

                        temp_ranges.push_back(other);
                    } else {
                        // We found an intersection. We can push the left and mid parts.
                        // The right part could still intersect with the following "other" range
                        let mut parts: Vec<Range> = current_range.intersection(other);
                        let right = parts.pop().unwrap();
                        for p in parts {
                            temp_ranges.push_back(p);
                        }
                        current_range = right;
                    }
                }
                if !inserted {
                    temp_ranges.push_back(current_range);
                }
                temp_ranges.extend(sorted_ranges.iter().copied());
                sorted_ranges = temp_ranges.iter().copied().collect();
            }
            ranges = sorted_ranges.iter().copied().collect();
        }

        ranges.iter().find(|range| range.contains(id)).unwrap().nb
    }
}

impl FromStr for LogisticSoftware {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions: Vec<SoftwareInstruction> =
            s.lines().map(|l| l.parse().unwrap()).collect();
        Ok(LogisticSoftware { instructions })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_11.txt").expect("Cannot open input file");
    let software: LogisticSoftware = s.parse().unwrap();
    println!(
        "Part1: The location ID for item 2026 is {}",
        software.location_id(2026)
    );
    println!(
        "Part2: Item 2026 is referenced by {} location IDs",
        software.nb_items(2026)
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part_1() {
        let software: LogisticSoftware = EXAMPLE_1.parse().unwrap();
        assert_eq!(software.location_id(2026), 3545);
    }

    #[test]
    fn test_part_2() {
        let software: LogisticSoftware = EXAMPLE_1.parse().unwrap();
        assert_eq!(software.nb_items(2026), 40);
    }
}
