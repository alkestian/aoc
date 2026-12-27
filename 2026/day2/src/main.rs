fn main() {
    let s = "roygbv";
    let pattern = String::from("obbvb");
    let mut total = 0;
    let mut from = "r";
    for chr in pattern.as_bytes() {
        let to = &chr.to_string();
        total += steps_between(s, from, to);
        from = to;
    }
}

fn steps_between(s: &str, from: &str, to: &str) -> usize {
    let len = s.len();
    let from_idx = s.find(from).expect("from not in string");
    let to_idx = s.find(to).expect("to not in string");

    (to_idx + len - from_idx - 1) % len + 1
}
