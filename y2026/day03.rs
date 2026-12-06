use libadventofcode::{ParseInputError, Part, parse_args};

static INPUT_STR: &str = include_str!("inputs/day_03.txt");

struct Bitmap {
    lines: Vec<[u64; 4]>,
}

fn parse_input_to_bitmap(input: &str) -> Result<Bitmap, ParseInputError> {
    let mut lines = Vec::new();

    for (lidx, line) in input.lines().enumerate() {
        let columns = lines.push_mut([0u64; 4]);

        for (cidx, bytes) in line.as_bytes().chunks(64).enumerate() {
            let mut chunk = 0u64;
            for (idx, byte) in bytes.iter().enumerate() {
                chunk |= match byte {
                    b'.' => 0,
                    b'#' => 1 << (63 - idx),
                    _ => {
                        return Err(ParseInputError {
                            line: lidx as u32 + 1,
                            column: cidx as u32 + 1,
                            message: "expected ground '.' or tree '#' cell",
                            inner: None,
                        });
                    }
                };
            }

            columns[cidx] = chunk;
        }
    }

    Ok(Bitmap { lines })
}

struct TreeList {
    width: usize,
    grid: Vec<bool>,
    // sorted by (y, x)
    trees: Vec<(u64, u64)>,
}

fn parse_input_to_treelist(input: &str) -> Result<TreeList, ParseInputError> {
    let width = input.lines().next().map(|l| l.len()).unwrap_or(0);

    // flat boolean grid for O(1) lookups
    let mut grid = vec![false; width * width];
    // trees sorted by (y, x)
    let mut trees: Vec<(u64, u64)> = Vec::new();

    for (y, row) in input.lines().enumerate() {
        for (x, &ch) in row.trim().as_bytes().iter().enumerate() {
            if ch == b'#' {
                grid[y * width + x] = true;
                trees.push((x as u64, y as u64));
            }
        }
    }

    Ok(TreeList { grid, trees, width })
}

const fn line_has_tree_at(chunks: &[u64], idx: usize) -> bool {
    const HIGHEST_ONE: u64 = 1u64 << 63;

    let leading_zeros = idx % 64;
    let chunk = chunks[idx / 64];
    let mask = HIGHEST_ONE >> leading_zeros;
    chunk & mask == mask
}

fn first_solution(map: &Bitmap) -> u64 {
    let mut squares = 0;
    let mut line_distances = Vec::with_capacity(32);

    for (lidx, line) in map.lines.iter().take(map.lines.len() - 1).enumerate() {
        line_distances.clear();

        for (cidx, &(mut chunk)) in line.iter().enumerate() {
            while chunk != 0 {
                let cdist = chunk.leading_zeros() as usize;
                let distance = cidx * 64 + cdist;

                line_distances.push(distance);

                chunk &= !(chunk.isolate_highest_one()); // remove the highest bit
            }
        }

        for &x2tree in line_distances.iter().rev() {
            for x1tree in line_distances.iter().copied().filter(|&d| x2tree > d) {
                let sq_dist = x2tree - x1tree - 1;
                if let Some(mline) = map.lines.get(lidx + 1 + sq_dist)
                    && line_has_tree_at(mline, x1tree)
                    && line_has_tree_at(mline, x2tree)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn second_solution(list: &TreeList) -> u64 {
    let is_tree = |x: i64, y: i64| -> bool {
        x >= 0
            && y >= 0
            && x < list.width as i64
            && y < list.width as i64
            && list.grid[(y * list.width as i64 + x) as usize]
    };

    let mut total: u64 = 0;
    for (i, &(ax, ay)) in list.trees.iter().enumerate() {
        for &(bx, by) in &list.trees[i + 1..] {
            let dx = bx as i64 - ax as i64;
            if dx <= 0 {
                continue;
            }
            let dy = by as i64 - ay as i64;

            // rotate the side vector 90 degrees to find the other two corners.
            if is_tree(bx as i64 - dy, by as i64 + dx) && is_tree(ax as i64 - dy, ay as i64 + dx) {
                total += 1;
            }
        }
    }

    total
}

fn main() {
    let config = parse_args(std::env::args());

    let squares = match config.part {
        Part::First => {
            let map = parse_input_to_bitmap(INPUT_STR).unwrap();
            first_solution(&map)
        }
        Part::Second => {
            let list = parse_input_to_treelist(INPUT_STR).unwrap();
            second_solution(&list)
        }
    };

    println!("squares: {squares}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_examples_single_square() {
        let inputs = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#",
        ];

        for input in inputs {
            let map = parse_input_to_bitmap(input).unwrap();
            let squares = first_solution(&map);
            assert_eq!(squares, 1);
        }
    }

    #[test]
    fn part_1_examples_two_squares() {
        let inputs = [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##.",
        ];

        for input in inputs {
            let map = parse_input_to_bitmap(input).unwrap();
            let squares = first_solution(&map);
            assert_eq!(squares, 2);
        }
    }

    #[test]
    fn part_1_examples_complex() {
        let inputs = [
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ];

        for (input, expected) in inputs {
            let map = parse_input_to_bitmap(input).unwrap();
            let squares = first_solution(&map);
            assert_eq!(squares, expected);
        }
    }
}
