use std::{collections::HashMap, fs};

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).expect("Should read file");
    part1_and_2(&input);
}

fn part1_and_2(input: &str) {
    let mut ids: HashMap<&str, u32> = HashMap::new();
    for id in input.split_whitespace() {
        *ids.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(&str, u32)> = ids.into_iter().collect();
    by_count.sort_unstable_by_key(|&(_, count)| count);

    let greatest: u64 = by_count
        .iter()
        .rev()
        .take(3)
        .map(|(id, _)| id.parse::<u64>().expect("should be numeric"))
        .product();

    let least: u64 = by_count
        .iter()
        .take(3)
        .map(|(id, _)| id.parse::<u64>().expect("should be numeric"))
        .product();

    println!("part1: {greatest}\npart2: {least}");
}
