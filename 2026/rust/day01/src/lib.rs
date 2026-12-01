use std::{cmp::Reverse, collections::HashMap};

type InputType = Vec<(u32, i32)>;
type OutType = u32;

pub fn parse(data: &str) -> InputType {
    let mut counts = HashMap::with_capacity(data.len() / 4);
    for i in data.lines() {
        *counts.entry(i.parse().unwrap()).or_insert(0) += 1;
    }
    counts.into_iter().collect::<Vec<_>>()
}

pub fn part1(mut input: InputType) -> OutType {
    input.sort_by_key(|(_, count)| Reverse(*count));
    input.iter().take(3).map(|(i, _)| i).product()
}

pub fn part2(mut input: InputType) -> OutType {
    input.sort_by_key(|(_, count)| *count);
    input.iter().take(3).map(|(i, _)| i).product()
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    generate_test!(EXAMPLE, 1, 186276);

    generate_test!(EXAMPLE, 2, 193050);

    generate_test! { 2026, 1, 1, 16309368}
    generate_test! { 2026, 1, 2, 60294190}
}
