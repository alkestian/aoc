use std::fs;

fn main() {
    let s = "roygbv";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/input.txt");
    let pattern = fs::read_to_string(path).expect("Should read file");
    let pattern = pattern.trim();
    let mut total = 0;
    let mut from = 'r';
    for chr in pattern.chars() {
        total += steps_between(s, from, chr);
        from = chr;
    }
    println!("{total}");
}

fn steps_between(s: &str, from: char, to: char) -> usize {
    let len = s.len();
    let from_idx = s.find(from).expect("from not in string");
    let to_idx = s.find(to).expect("to not in string");

    (to_idx + len - from_idx - 1) % len + 1
}
