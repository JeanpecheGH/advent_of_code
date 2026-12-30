use std::collections::HashSet;
use std::str::FromStr;

use rayon::prelude::*;

struct Forest {
    trees: Vec<(isize, isize)>,
}

impl Forest {
    fn nb_squares(&self) -> (usize, usize) {
        let len: usize = self.trees.len();
        let set: HashSet<(isize, isize)> = self.trees.iter().copied().collect();

        // We need to fold THEN reduce, because in rayon, a fold stills lands multiple results that need to be reduced
        // We can't use reduce directly, the output type is not aligned with the input type

        let (nb_squares, nb_rotated_squares): (usize, usize) = (0..len - 1)
            .into_par_iter()
            .flat_map(|i| {
                let (x_i, y_i) = self.trees[i];
                (i + 1..len)
                    .into_par_iter()
                    .map(|j| {
                        let (x_j, y_j) = self.trees[j];
                        ((x_i, y_i), (x_j, y_j))
                    })
                    .collect::<Vec<((isize, isize), (isize, isize))>>()
            })
            .fold(
                || (0usize, 0usize),
                |(mut acc_nb_squares, mut acc_nb_rotated_squares), ((x_i, y_i), (x_j, y_j))| {
                    let d_x = x_j - x_i;
                    let d_y = y_j - y_i;
                    // The second point must be under or at the same height
                    // And to the right
                    if d_x > 0 && d_y >= 0 {
                        // Test if the other corners (bottom left and bottom right) are trees
                        let bottom_right: (isize, isize) = (x_j - d_y, y_j + d_x);
                        let bottom_left: (isize, isize) = (x_i - d_y, y_i + d_x);
                        if set.contains(&bottom_right) && set.contains(&bottom_left) {
                            let flat: usize = (d_y == 0) as usize;
                            acc_nb_squares += flat;
                            acc_nb_rotated_squares += 1 - flat;
                        }
                    }
                    (acc_nb_squares, acc_nb_rotated_squares)
                },
            )
            .reduce(|| (0usize, 0usize), |a, b| (a.0 + b.0, a.1 + b.1));

        (nb_squares, nb_squares + nb_rotated_squares)
    }
}

impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trees: Vec<(isize, isize)> = s
            .lines()
            .enumerate()
            .flat_map(|(y, l)| {
                l.chars()
                    .enumerate()
                    .filter_map(|(x, c)| {
                        if c == '#' {
                            Some((x as isize, y as isize))
                        } else {
                            None
                        }
                    })
                    .collect::<Vec<(isize, isize)>>()
            })
            .collect();
        Ok(Forest { trees })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_03.txt").expect("Cannot open input file");
    let forest: Forest = s.parse().unwrap();
    let (nb_squares, nb_total_squares) = forest.nb_squares();
    println!("Part1: The forest contains {} squares", nb_squares);
    println!(
        "Part2: Counting the rotated squares, in contains {} squares",
        nb_total_squares
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "#.#.#
.....
#.#.#
.....
#.#.#
";
    const EXAMPLE_2: &str = "#####
#####
#####
#####
#####
";

    const EXAMPLE_3: &str = "#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE_4: &str = "#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn test_1_part_1() {
        let forest: Forest = EXAMPLE_1.parse().unwrap();
        assert_eq!(forest.nb_squares(), (5, 6));
    }
    #[test]
    fn test_2_part_1() {
        let forest: Forest = EXAMPLE_2.parse().unwrap();
        assert_eq!(forest.nb_squares(), (30, 50));
    }

    #[test]
    fn test_1_part_2() {
        let forest: Forest = EXAMPLE_3.parse().unwrap();
        assert_eq!(forest.nb_squares(), (1, 5));
    }

    #[test]
    fn test_2_part_2() {
        let forest: Forest = EXAMPLE_4.parse().unwrap();
        assert_eq!(forest.nb_squares(), (91, 196));
    }
}
