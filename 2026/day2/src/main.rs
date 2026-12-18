fn main() {
    let s = "roygbv";
    let pattern = String::from("obbvb");
    let total = 0;
    let from = "r";
    for chr in pattern.as_bytes() {
        let to = chr;
        total += steps_between(s, from, to);
    }
}

fn steps_between(s: &str, from: char, to: char) -> usize {
    let len = s.len();
    let from_idx = s.find(from).expect("from not in string");
    let to_idx = s.find(to).expect("to not in string");

    (to_idx + len - from_idx - 1) % len + 1
}
