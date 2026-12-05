use itertools::Itertools;
use std::collections::HashSet;
use parser::dig;
use winnow::{
    ascii::space1,
    combinator::{alt, delimited, preceded, separated},
    prelude::*,
};

type InputType = Microwave;
type OutType = usize;

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

pub struct Microwave {
    buttons: Vec<Button>,
}

fn parse_button(input: &mut &str) -> winnow::Result<Button> {
    alt((
        (dig::<usize>, "->", dig::<usize>).map(|(x, _, y)| Button::Replace(x, y)),
        preceded("*", dig::<usize>).map(Button::Mult),
        preceded("/", dig::<usize>).map(Button::Div),
        "oct".value(Button::Oct),
        "bksp".value(Button::Bksp),
        dig::<usize>.map(Button::Append),
    ))
    .parse_next(input)
}

pub fn parse(data: &str) -> InputType {
    let buttons = separated(0.., delimited("[", parse_button, "]"), space1)
        .parse(data.trim())
        .unwrap();
    Microwave { buttons }
}

fn press(button: &Button, val: usize) -> usize {
    match button {
        Button::Append(n) => match val {
            0 => *n,
            _ => val * 10 + n,
        },
        Button::Mult(n) => val * n,
        Button::Div(n) => val / n,
        Button::Replace(x, y) => val
            .to_string()
            .replace(&x.to_string(), &y.to_string())
            .parse()
            .unwrap(),
        Button::Oct => format!("{:o}", val).parse().unwrap(),
        Button::Bksp => val / 10,
    }
}

pub fn part1(input: InputType) -> OutType {
    let mut reached = HashSet::new();
    let mut current = HashSet::from([0]);

    for _ in 0..3 {
        current = current
            .iter()
            .cartesian_product(&input.buttons)
            .map(|(&val, button)| press(button, val))
            .collect();
        reached.extend(&current);
    }

    reached.iter().sum()
}

pub fn part2(input: InputType) -> OutType {
    const MAX: usize = 9999;
    let mut seen = vec![false; MAX + 1];
    let mut stack = vec![0];
    seen[0] = true;

    while let Some(val) = stack.pop() {
        for button in &input.buttons {
            let next = press(button, val);

            if next <= MAX && !seen[next] {
                seen[next] = true;
                stack.push(next);
            }
        }
    }

    seen.iter()
        .enumerate()
        .filter(|(_, s)| **s)
        .map(|(v, _)| v)
        .sum()
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

    generate_test!(EXAMPLE, 1, 4268);

    generate_test!(EXAMPLE, 2, 35332647);

    generate_test! { 2026, 5, 1, 25131}
    generate_test! { 2026, 5, 2, 40235559}
}
