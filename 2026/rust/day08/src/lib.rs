use parser::dig;
use winnow::{
    Parser,
    ascii::{alpha1, newline},
    combinator::{delimited, preceded},
};

type InputType = (Vec<char>, usize, usize);
type OutType = String;

pub fn parse(mut data: &str) -> InputType {
    let (seed, start, length) = (
        delimited("Seed: ", alpha1, newline),
        delimited("Password start: ", dig, newline),
        preceded("Password length: ", dig),
    )
        .parse_next(&mut data)
        .unwrap();

    (seed.chars().collect(), start, length)
}

pub fn part1((seed, starts_at, length): InputType) -> OutType {
    password(&seed, starts_at, length)
}

pub fn part2((seed, starts_at, length): InputType) -> OutType {
    password(&seed, starts_at + 100000000000000, length)
}

fn password(seed: &[char], starts_at: usize, length: usize) -> OutType {
    ((starts_at - 1)..(starts_at - 1 + length))
        .map(|i| nth_char(seed, i))
        .collect()
}

fn nth_char(seed: &[char], i: usize) -> char {
    let mut i = i;
    let size = seed.len();

    while i >= size {
        i -= size;

        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;

        i = 2 * (n - 1) - (i - sum);
    }

    seed[i]
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    generate_test!(EXAMPLE, 1, "dceacbed".to_string());

    generate_test!(EXAMPLE, 2, "edebcaac".to_string());

    generate_test! { 2026, 8, 1, "stnqtjcnqfwjcnsn".to_string()}
    generate_test! { 2026, 8, 2, "stfwncjtqstfwjcq".to_string()}
}
