type InputType = usize;
type OutType = usize;

#[allow(unused_variables)]
pub fn parse(data: &str) -> InputType {
    1
}

#[allow(unused_variables)]
pub fn part1(input: InputType) -> OutType {
    input
}

#[allow(unused_variables)]
pub fn part2(input: InputType) -> OutType {
    input
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8"#;

    generate_test!(EXAMPLE, 1, 0);

    generate_test!(EXAMPLE, 2, 0);

    generate_test! { 2026, 8, 1, 0}
    generate_test! { 2026, 8, 2, 0}
}
