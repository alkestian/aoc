use std::fs;

fn main() {
    let s = "roygbv";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/input.txt");
    let pattern = fs::read_to_string(path).expect("Should read file");
    let pattern = pattern.trim();
    let total = 0;
    let from = pattern
        .chars()
        .nth(0)
        .expect("the first index is populated");
    part1(s, pattern, total, from);
    part2(s, pattern);
}

fn part1(s: &str, pattern: &str, mut total: usize, mut from: char) {
    for chr in pattern.chars() {
        total += steps_between(s, from, chr);
        from = chr;
    }
    println!("{total}");
}

fn part2(s: &str, pattern: &str) {
    let mut counts: Vec<(char, usize)> = s.chars().map(|c| (c, 0)).collect();
    for ch in pattern.chars() {
        if let Some((_, count)) = counts.iter_mut().find(|(c, _)| *c == ch) {
            *count += 1;
        }
    }

    let mut from = 'r';
    let mut total = 0;

    loop {
        let mut opts: Vec<(usize, char)> = Vec::new();
        for (colour, count) in &counts {
            if *count == 0 {
                continue;
            }
            let steps = steps_between(s, from, *colour);
            opts.push((steps, *colour));
        }

        if opts.is_empty() {
            break;
        }

        opts.sort();
        opts.reverse();

        let (steps, ch) = opts[0];
        if let Some((_, count)) = counts.iter_mut().find(|(c, _)| *c == ch) {
            *count -= 1;
        }
        total += steps;
        from = ch;
    }

    println!("{total}");
}

fn steps_between(s: &str, from: char, to: char) -> usize {
    let len = s.len();
    let from_idx = s.find(from).expect("from not in string");
    let to_idx = s.find(to).expect("to not in string");

    (to_idx + len - from_idx - 1) % len + 1
}
