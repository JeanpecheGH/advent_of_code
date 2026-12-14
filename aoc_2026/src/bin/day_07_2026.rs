use itertools::Itertools;
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{alpha1, char};
use nom::combinator::opt;
use nom::sequence::{preceded, separated_pair, terminated};
use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use util::basic_parser::parse_isize;

use nom::Parser;
use util::coord::PosF;

#[derive(Clone, Debug)]
enum Instruction {
    At(String, PosF),
    From(String, PosF, String),
    Between(String, String, String),
}

impl Instruction {
    fn target(&self) -> String {
        match &self {
            Instruction::At(target, _) => target.clone(),
            Instruction::From(target, _, _) => target.clone(),
            Instruction::Between(target, _, _) => target.clone(),
        }
    }
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_at(s: &str) -> IResult<&str, Instruction> {
            let (s, key) = terminated(alpha1, tag(" is at ")).parse(s)?;
            let (s, (x, y)) = separated_pair(parse_isize, char(','), parse_isize).parse(s)?;
            Ok((
                s,
                Instruction::At(key.to_string(), PosF(x as f64, y as f64)),
            ))
        }

        fn parse_from(s: &str) -> IResult<&str, Instruction> {
            let (s, key) = terminated(alpha1, tag(" is ")).parse(s)?;
            let (s, (x, y)) = separated_pair(
                preceded(opt(char('+')), parse_isize),
                char(','),
                preceded(opt(char('+')), parse_isize),
            )
            .parse(s)?;
            let (s, a) = preceded(tag(" from "), alpha1).parse(s)?;
            Ok((
                s,
                Instruction::From(key.to_string(), PosF(x as f64, y as f64), a.to_string()),
            ))
        }

        fn parse_between(s: &str) -> IResult<&str, Instruction> {
            let (s, key) = terminated(alpha1, tag(" is between ")).parse(s)?;
            let (s, (a, b)) = separated_pair(alpha1, tag(" and "), alpha1).parse(s)?;
            Ok((
                s,
                Instruction::Between(key.to_string(), a.to_string(), b.to_string()),
            ))
        }

        fn parse_instruction(s: &str) -> IResult<&str, Instruction> {
            let (s, instr) = alt((parse_at, parse_from, parse_between)).parse(s)?;
            Ok((s, instr))
        }

        Ok(parse_instruction(s).unwrap().1)
    }
}

struct EmergencyInstructions {
    instructions: Vec<Instruction>,
}

impl EmergencyInstructions {
    fn build_equal_map(instructions: &mut Vec<Instruction>) -> HashMap<String, Vec<String>> {
        let mut equals: HashMap<String, Vec<String>> = HashMap::new();
        let mut to_remove: HashSet<usize> = HashSet::new();
        let mut to_add: Vec<Instruction> = Vec::new();
        for ((i, instr_1), (j, instr_2)) in instructions.iter().enumerate().tuple_combinations() {
            match (instr_1, instr_2) {
                // Process Instruction::From in double (A is X from C && B is X from C meaning A==B)
                (Instruction::From(a, dist_1, b), Instruction::From(c, dist_2, d))
                    if dist_1 == dist_2 =>
                {
                    if a == c {
                        equals.entry(b.to_string()).or_default().push(d.to_string());
                        equals.entry(d.to_string()).or_default().push(b.to_string());
                        to_remove.insert(i);
                        to_remove.insert(j);
                    } else if b == d {
                        equals.entry(a.to_string()).or_default().push(c.to_string());
                        equals.entry(c.to_string()).or_default().push(a.to_string());
                        to_remove.insert(i);
                        to_remove.insert(j);
                    }
                }
                // Process Instruction::Between in double (A is between B and C && A is between D and C meaning B==D)
                (Instruction::Between(a, b, c), Instruction::Between(d, e, f)) => {
                    if a == d {
                        if b == e {
                            equals.entry(c.to_string()).or_default().push(f.to_string());
                            equals.entry(f.to_string()).or_default().push(c.to_string());
                            to_remove.insert(i);
                            to_remove.insert(j);
                        } else if c == f {
                            equals.entry(b.to_string()).or_default().push(e.to_string());
                            equals.entry(e.to_string()).or_default().push(b.to_string());
                            to_remove.insert(i);
                            to_remove.insert(j);
                        } else if b == f {
                            equals.entry(c.to_string()).or_default().push(e.to_string());
                            equals.entry(e.to_string()).or_default().push(c.to_string());
                            to_remove.insert(i);
                            to_remove.insert(j);
                        } else if c == e {
                            equals.entry(b.to_string()).or_default().push(f.to_string());
                            equals.entry(f.to_string()).or_default().push(b.to_string());
                            to_remove.insert(i);
                            to_remove.insert(j);
                        }
                    } else if (b == e && c == f) || (b == f && c == e) {
                        equals.entry(a.to_string()).or_default().push(d.to_string());
                        equals.entry(d.to_string()).or_default().push(a.to_string());
                        to_remove.insert(i);
                        to_remove.insert(j);
                    }
                }
                // Process parallelograms (A is X from B, C is -X from D, E between A and D, F between B and C) => E is X from F
                (Instruction::From(a, dist_1, b), Instruction::From(c, dist_2, d))
                    if dist_1.add(*dist_2) == PosF(0.0, 0.0) =>
                {
                    let (k, instr_1) = instructions
                        .iter()
                        .enumerate()
                        .find(|(_, instr)| matches!(instr, Instruction::Between(_, from, to) if (from == a && to == d) || (from == d && to == a)))
                        .unwrap();
                    let (l, instr_2) = instructions
                        .iter()
                        .enumerate()
                        .find(|(_, instr)|  matches!(instr, Instruction::Between(_, from, to) if (from == b && to == c) || (from == c && to == b)))
                        .unwrap();

                    let new_instr: Instruction =
                        Instruction::From(instr_1.target(), *dist_1, instr_2.target());
                    to_add.push(new_instr);

                    to_remove.insert(i);
                    to_remove.insert(j);
                    to_remove.insert(k);
                    to_remove.insert(l);
                }
                // All other instructions will be treated later
                (_, _) => (),
            }
        }
        for i in to_remove.into_iter().sorted().rev() {
            instructions.remove(i);
        }
        instructions.extend(to_add);

        equals
    }

    fn contains_key(
        key: &str,
        equals: &HashMap<String, Vec<String>>,
        positions: &HashMap<String, PosF>,
    ) -> bool {
        positions.contains_key(key)
            || equals
                .get(key)
                .unwrap_or(&Vec::new())
                .iter()
                .any(|alias| positions.contains_key(alias))
    }

    fn position(
        key: &str,
        equals: &HashMap<String, Vec<String>>,
        positions: &HashMap<String, PosF>,
    ) -> PosF {
        let &p = positions.get(key).unwrap_or_else(|| {
            equals
                .get(key)
                .unwrap_or(&Vec::new())
                .iter()
                .find_map(|alias| {
                    if positions.contains_key(alias) {
                        Some(positions.get(alias).unwrap())
                    } else {
                        None
                    }
                })
                .unwrap()
        });
        p
    }

    fn find_elements(&self) -> (PosF, PosF) {
        let mut remaining_instructions = self.instructions.to_vec();
        let equals: HashMap<String, Vec<String>> =
            EmergencyInstructions::build_equal_map(&mut remaining_instructions);
        let mut positions: HashMap<String, PosF> = HashMap::new();

        loop {
            let nb_instr: usize = remaining_instructions.len();
            for (i, equals) in equals.iter() {
                let opt_p: Option<PosF> = positions.get(i).copied();
                if let Some(p) = opt_p {
                    for e in equals {
                        positions.insert(e.to_string(), p);
                    }
                }
            }
            let mut new_instructions: Vec<Instruction> = Vec::new();

            while let Some(instruction) = remaining_instructions.pop() {
                match &instruction {
                    Instruction::At(target, p) => {
                        let _ = positions.insert(target.to_string(), *p);
                    }
                    Instruction::From(target, to_move, from)
                        if EmergencyInstructions::contains_key(from, &equals, &positions) =>
                    {
                        let p = EmergencyInstructions::position(from, &equals, &positions);
                        let target_p: PosF = PosF(p.0 + to_move.0, p.1 + to_move.1);
                        let _ = positions.insert(target.to_string(), target_p);
                    }
                    Instruction::From(target, to_move, from)
                        if EmergencyInstructions::contains_key(target, &equals, &positions) =>
                    {
                        let p = EmergencyInstructions::position(target, &equals, &positions);
                        let from_p: PosF = PosF(p.0 - to_move.0, p.1 - to_move.1);
                        let _ = positions.insert(from.to_string(), from_p);
                    }
                    Instruction::From(_, _, _) => {
                        new_instructions.push(instruction.clone());
                    }
                    Instruction::Between(target, a, b)
                        if EmergencyInstructions::contains_key(a, &equals, &positions)
                            && EmergencyInstructions::contains_key(b, &equals, &positions) =>
                    {
                        let PosF(a_x, a_y) =
                            EmergencyInstructions::position(a, &equals, &positions);
                        let PosF(b_x, b_y) =
                            EmergencyInstructions::position(b, &equals, &positions);
                        let target_p: PosF = PosF((a_x + b_x) / 2f64, (a_y + b_y) / 2f64);
                        let _ = positions.insert(target.to_string(), target_p);
                    }
                    Instruction::Between(target, a, b)
                        if EmergencyInstructions::contains_key(target, &equals, &positions)
                            && EmergencyInstructions::contains_key(a, &equals, &positions) =>
                    {
                        let PosF(t_x, t_y) =
                            EmergencyInstructions::position(target, &equals, &positions);
                        let PosF(a_x, a_y) =
                            EmergencyInstructions::position(a, &equals, &positions);
                        let b_p: PosF = PosF(t_x + t_x - a_x, t_y + t_y - a_y);
                        let _ = positions.insert(b.to_string(), b_p);
                    }
                    Instruction::Between(target, a, b)
                        if EmergencyInstructions::contains_key(target, &equals, &positions)
                            && EmergencyInstructions::contains_key(b, &equals, &positions) =>
                    {
                        let PosF(t_x, t_y) =
                            EmergencyInstructions::position(target, &equals, &positions);
                        let PosF(b_x, b_y) =
                            EmergencyInstructions::position(b, &equals, &positions);
                        let a_p: PosF = PosF(t_x + t_x - b_x, t_y + t_y - b_y);
                        let _ = positions.insert(a.to_string(), a_p);
                    }
                    Instruction::Between(_, _, _) => {
                        new_instructions.push(instruction.clone());
                    }
                }
            }
            remaining_instructions = new_instructions;
            let new_nb_instr: usize = remaining_instructions.len();

            if nb_instr == new_nb_instr {
                break;
            }
        }
        (
            EmergencyInstructions::position("SHOVEL", &equals, &positions),
            EmergencyInstructions::position("X", &equals, &positions),
        )
    }
}

impl FromStr for EmergencyInstructions {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let instructions: Vec<Instruction> = s.lines().map(|l| l.parse().unwrap()).collect();
        Ok(EmergencyInstructions { instructions })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_07.txt").expect("Cannot open input file");
    let instr: EmergencyInstructions = s.parse().unwrap();
    let (shovel, x) = instr.find_elements();
    println!(
        "Part1: The shovel is in {},{}",
        shovel.0 as usize, shovel.1 as usize
    );
    println!("Part2: The X is in {},{}", x.0 as usize, x.1 as usize);
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is at 1,1
";

    #[test]
    fn test_part_1() {
        let instr: EmergencyInstructions = EXAMPLE_1.parse().unwrap();
        let (shovel, _) = instr.find_elements();
        assert_eq!(shovel, PosF(10185f64, 13797f64));
    }
}
