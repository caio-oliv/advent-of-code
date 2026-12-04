use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    num::ParseIntError,
};

use libadventofcode::{Part, parse_args};

type ID = u64;

fn frequency_list(id_list: &[ID]) -> HashMap<ID, u32> {
    let mut freq_list = HashMap::new();

    for &id in id_list {
        freq_list
            .entry(id)
            .and_modify(|count| {
                *count += 1;
            })
            .or_insert(1);
    }

    freq_list
}

fn most_frequent_ids(freq_list: &HashMap<ID, u32>, k: usize) -> BinaryHeap<Reverse<(u32, ID)>> {
    let mut most_freq = BinaryHeap::with_capacity(k + 1);

    let mut iter = freq_list.iter().fuse();

    while let Some((&id, &count)) = iter.next()
        && most_freq.len() < k
    {
        most_freq.push(Reverse((count, id)));
    }

    for (&id, &count) in iter {
        most_freq.push(Reverse((count, id)));
        most_freq.pop();
    }

    most_freq
}

fn least_frequent_ids(freq_list: &HashMap<ID, u32>, k: usize) -> BinaryHeap<(u32, ID)> {
    let mut least_freq = BinaryHeap::with_capacity(k + 1);

    let mut iter = freq_list.iter().fuse();

    while let Some((&id, &count)) = iter.next()
        && least_freq.len() < k
    {
        least_freq.push((count, id));
    }

    for (&id, &count) in iter {
        least_freq.push((count, id));
        least_freq.pop();
    }

    least_freq
}

fn first_solution(id_list: &[ID], k: usize) -> u64 {
    let freq_list = frequency_list(id_list);
    let most_freq = most_frequent_ids(&freq_list, k);

    let mut mult = 1;
    for Reverse((_count, id)) in most_freq {
        mult *= id;
    }

    mult
}

fn second_solution(id_list: &[ID], k: usize) -> u64 {
    let freq_list = frequency_list(id_list);
    let most_freq = least_frequent_ids(&freq_list, k);

    let mut mult = 1;
    for (_count, id) in most_freq {
        mult *= id;
    }

    mult
}

static INPUT_STR: &str = include_str!("inputs/day_01.txt");

fn parse_input(input: &str) -> Result<Vec<u64>, ParseIntError> {
    let mut list = Vec::with_capacity(512);

    for line in input.lines() {
        let num = line.trim().parse::<u64>()?;
        list.push(num);
    }

    Ok(list)
}

fn main() {
    let config = parse_args(std::env::args());

    let list = parse_input(INPUT_STR).unwrap();

    let result = match config.part {
        Part::First => first_solution(&list, 3),
        Part::Second => second_solution(&list, 3),
    };

    println!("result: {result}");
}
