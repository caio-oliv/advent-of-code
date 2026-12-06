use libadventofcode::{ParseInputError, Part, parse_args};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Waypoint {
    const fn forward_order() -> [Self; 6] {
        [
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Blue,
            Self::Violet,
        ]
    }

    const fn from_ascii(ascii: u8) -> Option<Self> {
        match ascii {
            b'r' => Some(Self::Red),
            b'o' => Some(Self::Orange),
            b'y' => Some(Self::Yellow),
            b'g' => Some(Self::Green),
            b'b' => Some(Self::Blue),
            b'v' => Some(Self::Violet),
            _ => None,
        }
    }

    const fn forward_distance(&self, other: &Self) -> u8 {
        let curr = *self as u8;
        let next = *other as u8;

        if curr < next {
            next - curr
        } else {
            next + 6 - curr
        }
    }
}

fn first_solution(program: &[Waypoint]) -> u64 {
    let mut curr = Waypoint::Red;

    let mut distance = 0u64;
    for next in program {
        distance += curr.forward_distance(next) as u64;
        curr = *next;
    }

    distance
}

fn second_solution(program: &[Waypoint]) -> u64 {
    // [Red, Orange, Yellow, Green, Blue, Violet]
    let mut count = [0u64; 6];

    for &next in program {
        count[next as usize - 1] += 1;
    }

    // [Red, Violet, Blue, Green, Yellow, Orange]
    let order: [Waypoint; 6] = {
        let mut order = Waypoint::forward_order();
        order[1..].reverse();
        order
    };
    count[1..].reverse();

    let mut curr = Waypoint::Red;
    let mut distance = 0;
    for (count, next) in count.into_iter().zip(order) {
        if count == 0 {
            continue;
        }

        let jump = (count - 1) * 6;
        let step = curr.forward_distance(&next) as u64;
        distance += jump + step;
        curr = next;
    }

    distance
}

static INPUT_STR: &str = include_str!("inputs/day_02.txt");

fn parse_input(input: &str) -> Result<Vec<Waypoint>, ParseInputError> {
    let mut list = Vec::with_capacity(input.len());

    for (idx, &byte) in input.as_bytes().iter().enumerate() {
        let way = Waypoint::from_ascii(byte).ok_or_else(|| ParseInputError {
            line: 1,
            column: idx as u32 + 1,
            message: "expected a valid Waypoint",
            inner: None,
        })?;
        list.push(way);
    }

    Ok(list)
}

fn main() {
    let config = parse_args(std::env::args());

    let program = parse_input(INPUT_STR).unwrap();

    let distance = match config.part {
        Part::First => first_solution(&program),
        Part::Second => second_solution(&program),
    };

    println!("distance: {distance}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_part_1_examples() {
        {
            let program = parse_input("obbvb").unwrap();
            let distance = first_solution(&program);
            assert_eq!(distance, 16);
        }
        {
            let program = parse_input("roygbv").unwrap();
            let distance = first_solution(&program);
            assert_eq!(distance, 11);
        }
        {
            let program = parse_input("vbgyor").unwrap();
            let distance = first_solution(&program);
            assert_eq!(distance, 30);
        }
        {
            let program = parse_input("vvvvvv").unwrap();
            let distance = first_solution(&program);
            assert_eq!(distance, 35);
        }
    }

    #[test]
    fn check_part_2_examples() {
        {
            let program = parse_input("rybryb").unwrap();
            let distance = second_solution(&program);
            assert_eq!(distance, 32);
        }
        {
            let program = parse_input("vrvbvg").unwrap();
            let distance = second_solution(&program);
            assert_eq!(distance, 33);
        }
        {
            let program = parse_input("groovyyoyo").unwrap();
            let distance = second_solution(&program);
            assert_eq!(distance, 55);
        }
        {
            let program = parse_input("roygbvroygbvroygbv").unwrap();
            let distance = second_solution(&program);
            assert_eq!(distance, 103);
        }
    }
}
