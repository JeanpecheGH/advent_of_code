use itertools::Itertools;
use std::str::FromStr;

struct Containers {
    ids: Vec<usize>,
}

impl Containers {
    fn solve(&self) -> (usize, usize) {
        let sorted_ids: Vec<usize> = self
            .ids
            .iter()
            .counts()
            .into_iter()
            .sorted_by(|(_, v1), (_, v2)| v1.cmp(v2))
            .map(|(&id, _)| id)
            .collect();
        let least_common: usize = sorted_ids.iter().take(3).product();
        let most_common: usize = sorted_ids.iter().rev().take(3).product();
        (least_common, most_common)
    }
}

impl FromStr for Containers {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ids: Vec<usize> = s.lines().map(|l| l.parse().unwrap()).collect();
        Ok(Containers { ids })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_01.txt").expect("Cannot open input file");
    let m: Containers = s.parse().unwrap();
    let (least_common, most_common) = m.solve();
    println!(
        "Part1: The product of the 3 most common IDs is {}",
        most_common
    );
    println!(
        "Part1: The product of the 3 least common IDs is {}",
        least_common
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test() {
        let m: Containers = EXAMPLE_1.parse().unwrap();
        let (least_common, most_common) = m.solve();
        assert_eq!(most_common, 186276);
        assert_eq!(least_common, 193050);
    }
}
