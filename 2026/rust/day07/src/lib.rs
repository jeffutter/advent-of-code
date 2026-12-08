use std::collections::HashMap;

use num_rational::Ratio;
use parser::{FromDig, signed_dig_pair};
use util::{Pos, Vector};
use winnow::{
    ModalResult, Parser,
    ascii::newline,
    combinator::{alt, separated},
    token::take_while,
};

type InputType = Instructions;
type OutType = String;

/// Every line of the input. A point may have several lines or none.
#[derive(Debug)]
pub struct Instructions {
    instructions: Vec<(String, Instruction)>,
}

/// Exact, so that a point counts as determined without any tolerance.
type Num = Ratio<i128>;

/// A sum of points times coefficients that equals `rhs`, which holds x and y
/// since both follow the same equations.
struct Equation<'a> {
    terms: HashMap<&'a str, Num>,
    rhs: [Num; 2],
}

impl Equation<'_> {
    /// Removes `point` from this equation using `pivot`, an equation in which
    /// `point` has the coefficient 1.
    fn eliminate(&mut self, point: &str, pivot: &Self) {
        let Some(&k) = self.terms.get(point) else {
            return;
        };
        for (&name, &coefficient) in &pivot.terms {
            *self.terms.entry(name).or_default() -= k * coefficient;
        }
        self.terms
            .retain(|_, coefficient| *coefficient.numer() != 0);
        self.rhs = [0, 1].map(|axis| self.rhs[axis] - k * pivot.rhs[axis]);
    }
}

impl Instructions {
    /// The position of every point that the lines pin down. Lines can depend on
    /// each other in loops and be read in any direction, so they are solved
    /// together by Gauss-Jordan elimination.
    fn solve(&self) -> HashMap<&str, Pos<i32>> {
        // Keyed by the point each equation is solved for. No key appears in any
        // other of these equations.
        let mut pivots: HashMap<&str, Equation> = HashMap::new();

        for (name, instruction) in &self.instructions {
            let name = name.as_str();
            let (terms, rhs) = match instruction {
                Instruction::IsAt(p) => (vec![(name, 1)], [p.x, p.y]),
                Instruction::IsFrom(a, v) => (vec![(name, 1), (a, -1)], [v.x, v.y]),
                Instruction::IsBetween(a, b) => (vec![(name, 2), (a, -1), (b, -1)], [0, 0]),
            };
            let mut equation = Equation {
                terms: HashMap::new(),
                rhs: rhs.map(|v| Num::from(i128::from(v))),
            };
            for (point, coefficient) in terms {
                *equation.terms.entry(point).or_default() += Num::from(coefficient);
            }

            for (point, pivot) in &pivots {
                equation.eliminate(point, pivot);
            }

            let Some((&point, &k)) = equation.terms.iter().next() else {
                assert!(
                    equation.rhs.iter().all(|v| *v.numer() == 0),
                    "contradictory instruction for point {name}"
                );
                continue;
            };
            equation.terms.values_mut().for_each(|c| *c /= k);
            equation.rhs = equation.rhs.map(|v| v / k);

            for other in pivots.values_mut() {
                other.eliminate(point, &equation);
            }
            pivots.insert(point, equation);
        }

        // An equation with no other point left in it gives a position.
        pivots
            .into_iter()
            .filter(|(_, equation)| equation.terms.len() == 1)
            .map(|(point, equation)| {
                let [x, y] = equation
                    .rhs
                    .map(|v| i32::try_from(v.round().to_integer()).unwrap());
                (point, Pos::new(x, y))
            })
            .collect()
    }
}

#[derive(Debug)]
pub enum Instruction {
    IsAt(Pos<i32>),
    IsFrom(String, Vector<i32>),
    IsBetween(String, String),
}

fn point_name(input: &mut &str) -> ModalResult<String> {
    take_while(1.., 'A'..='Z')
        .map(|s: &str| s.to_string())
        .parse_next(input)
}

fn parse_is_at(input: &mut &str) -> ModalResult<(String, Instruction)> {
    (point_name, " is at ", i32::from_dig, ",", i32::from_dig)
        .map(|(s, _, x, _, y)| (s, Instruction::IsAt(Pos::new(x, y))))
        .parse_next(input)
}

fn parse_is_from(input: &mut &str) -> ModalResult<(String, Instruction)> {
    (
        point_name,
        " is ",
        signed_dig_pair(","),
        " from ",
        point_name,
    )
        .map(|(s1, _, pair, _, s2)| (s1, Instruction::IsFrom(s2, Vector::new(pair.0, pair.1))))
        .parse_next(input)
}

fn parse_is_between(input: &mut &str) -> ModalResult<(String, Instruction)> {
    (point_name, " is between ", point_name, " and ", point_name)
        .map(|(s1, _, s2, _, s3)| (s1, Instruction::IsBetween(s2, s3)))
        .parse_next(input)
}

fn parse_line(input: &mut &str) -> ModalResult<(String, Instruction)> {
    alt((parse_is_at, parse_is_from, parse_is_between)).parse_next(input)
}

fn parse_insturctions(input: &mut &str) -> ModalResult<Instructions> {
    separated(1.., parse_line, newline)
        .map(|instructions| Instructions { instructions })
        .parse_next(input)
}

pub fn parse(mut data: &str) -> InputType {
    parse_insturctions(&mut data).unwrap()
}

fn locate(input: &Instructions, name: &str) -> String {
    let solved = input.solve();
    let pos = solved
        .get(name)
        .unwrap_or_else(|| panic!("the instructions do not determine {name}"));
    format!("{},{}", pos.x, pos.y)
}

pub fn part1(input: InputType) -> OutType {
    locate(&input, "SHOVEL")
}

pub fn part2(input: InputType) -> OutType {
    // The barrel is buried under a giant X: the location named "X".
    locate(&input, "X")
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    generate_test!(EXAMPLE, 1, "10185,13797");

    generate_test! { 2026, 7, 1, "11866,13526"}
    generate_test! { 2026, 7, 2, "14335,14975"}
}
