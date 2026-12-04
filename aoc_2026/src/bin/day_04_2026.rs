use itertools::Itertools;
use std::str::FromStr;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Option<Color> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct Barcode {
    colors: Vec<Option<Color>>,
}

impl Barcode {
    fn nb_instructions(&self) -> usize {
        (1usize..)
            .find(|&len| {
                (0..len).all(|i| {
                    // Check that all i-spaced colors are none or the same
                    self.colors
                        .iter()
                        .skip(i)
                        .step_by(len)
                        .filter(|c| c.is_some())
                        .all_equal()
                })
            })
            .unwrap()
    }
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors: Vec<Option<Color>> = s
            .lines()
            .next()
            .unwrap()
            .chars()
            .map(Color::from_char)
            .collect();
        Ok(Barcode { colors })
    }
}

struct Port {
    codes: Vec<Barcode>,
}

impl Port {
    fn nb_instructions(&self) -> usize {
        self.codes.iter().map(|code| code.nb_instructions()).sum()
    }
    fn nb_instructions_giant(&self) -> usize {
        let colors: Vec<Option<Color>> = self.codes.iter().flat_map(|b| b.colors.clone()).collect();
        let barcode: Barcode = Barcode { colors };
        barcode.nb_instructions()
    }
}

impl FromStr for Port {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let codes: Vec<Barcode> = s.lines().map(|l| l.parse().unwrap()).collect();
        Ok(Port { codes })
    }
}

fn main() {
    let now = std::time::Instant::now();
    let s = util::file_as_string("aoc_2026/input/day_04.txt").expect("Cannot open input file");
    let port: Port = s.parse().unwrap();
    println!(
        "Part1: {} instructions are needed to read all the barcodes",
        port.nb_instructions()
    );
    println!(
        "Part2: {} instructions are needed to read the giant barcode",
        port.nb_instructions_giant()
    );
    println!("Computing time: {:?}", now.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_1: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    const EXAMPLE_2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part_1() {
        let port: Port = EXAMPLE_1.parse().unwrap();
        assert_eq!(port.nb_instructions(), 16);
    }

    #[test]
    fn test_part_2() {
        let port: Port = EXAMPLE_2.parse().unwrap();
        assert_eq!(port.nb_instructions_giant(), 16);
    }
}
