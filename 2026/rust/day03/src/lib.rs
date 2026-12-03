use std::collections::HashSet;

use util::{Pos, Square};

type P = Pos<isize>;
type S = Square<isize>;
type InputType = HashSet<P>;
type OutType = usize;

#[allow(unused_variables)]
pub fn parse(data: &str) -> InputType {
    let mut board = HashSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => {
                    board.insert(Pos::new(x as isize, y as isize));
                }
                '.' => (),
                _ => unimplemented!(),
            }
        }
    }

    board
}

fn squares(input: &InputType) -> HashSet<S> {
    let mut squares = HashSet::new();

    for p in input {
        for c in input {
            if p == c {
                continue;
            }

            let edge = p.vector_to(c);

            for sideways in edge.perpendiculars() {
                let p_opposite = p.offset(&sideways);
                let c_opposite = c.offset(&sideways);

                if input.contains(&p_opposite) && input.contains(&c_opposite) {
                    squares.extend(Square::new(p.clone(), c.clone(), p_opposite, c_opposite));
                }
            }
        }
    }

    squares
}

fn is_aligned(s: &S) -> bool {
    let xs: HashSet<isize> = [&s.p1, &s.p2, &s.p3, &s.p4].iter().map(|c| c.x).collect();
    xs.len() == 2
}

pub fn part1(input: InputType) -> OutType {
    squares(&input).iter().filter(|s| is_aligned(s)).count()
}

pub fn part2(input: InputType) -> OutType {
    squares(&input).len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;
    use util::generate_test;

    macro_rules! example {
        ($name:ident, $part:ident, $want:expr, $grid:literal) => {
            #[test]
            fn $name() {
                let grid = indoc!($grid);
                assert_eq!($part(parse(grid)), $want, "{grid}");
            }
        };
    }

    example! { part1_example_01, part1, 1, "
        #...#
        .....
        .....
        .....
        #...#
    "}

    example! { part1_example_02, part1, 1, "
        .#..#
        .....
        .....
        .#..#
        .....
    "}

    example! { part1_example_03, part1, 1, "
        .....
        .....
        .##..
        .##..
        .....
    "}

    example! { part1_example_04, part1, 1, "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}

    example! { part1_example_05, part1, 2, "
        #..#
        .##.
        .##.
        #..#
    "}

    example! { part1_example_06, part1, 2, "
        #...#
        .....
        ..#.#
        .....
        #.#.#
    "}

    example! { part1_example_07, part1, 2, "
        #...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#
    "}

    example! { part1_example_08, part1, 2, "
        .##..
        .##.#
        .....
        #.##.
        ..##.
    "}

    example! { part1_example_09, part1, 5, "
        #.#.#
        .....
        #.#.#
        .....
        #.#.#
    "}

    example! { part1_example_10, part1, 30, "
        #####
        #####
        #####
        #####
        #####
    "}

    example! { part2_example_01, part2, 1, "
        #...#
        .....
        .....
        .....
        #...#
    "}

    example! { part2_example_02, part2, 1, "
        .#...
        ....#
        .....
        #....
        ...#.
    "}

    example! { part2_example_03, part2, 1, "
        ..#..
        .....
        #...#
        .....
        ..#..
    "}

    example! { part2_example_04, part2, 1, "
        ....#..
        .......
        #......
        .......
        ......#
        .......
        ..#....
    "}

    example! { part2_example_05, part2, 6, "
        #..#..#
        .......
        .......
        #..#..#
        .......
        .......
        #..#..#
    "}

    example! { part2_example_06, part2, 6, "
        ..#....
        ....#..
        .#....#
        ...#...
        #....#.
        ..#....
        ....#..
    "}

    example! { part2_example_07, part2, 5, "
        #.###
        .##.#
        ##.##
        .#.#.
        .##.#
    "}

    example! { part2_example_08, part2, 196, "
        #######
        #######
        #######
        #######
        #######
        #######
        #######
    "}

    generate_test! { 2026, 3, 1, 340}
    generate_test! { 2026, 3, 2, 1353}
}
