use std::{cmp::Reverse, collections::HashMap, fs};

fn main() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/input.txt");
    let input = fs::read_to_string(path).expect("Should read file");
    part1(&input);
    part2(&input);
}

fn part1(input: &String) {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for id in input.split_whitespace() {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut hash_vec: Vec<(&str, u32)> = counts.into_iter().collect();
    hash_vec.sort_unstable_by_key(|&(_, count)| Reverse(count));

    let top3 = &hash_vec[..3];
    let mut result = 1;
    for (id, _) in top3 {
        let num: u64 = id.parse().expect("id should be numeric");
        result *= num;
    }

    println!("top 3: {}", result);
}

fn part2(input: &String) {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for id in input.split_whitespace() {
        let count = counts.entry(id).or_insert(0);
        *count += 1;
    }

    let mut hash_vec: Vec<(&str, u32)> = counts.into_iter().collect();
    hash_vec.sort_unstable_by_key(|&(_, count)| count);

    let last3 = &hash_vec[..3];
    let mut result = 1;
    for (id, _) in last3 {
        let num: u64 = id.parse().expect("id should be numeric");
        result *= num;
    }

    println!("last 3: {}", result);
}
