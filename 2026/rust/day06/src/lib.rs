use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt,
};

use parser::{dig, separated_digits};
use util::Pos;
use winnow::{
    ascii::{line_ending, multispace0},
    combinator::{separated, terminated},
    error::ErrMode,
    prelude::*,
};

type InputType = Grid;
type OutType = usize;

/// An undirected graph of lights. Every wire is stored in both directions,
/// and the sets dedupe a wire listed from both ends.
pub struct Grid {
    neighbours: HashMap<usize, HashSet<usize>>,
}

impl Grid {
    fn connect(&mut self, a: usize, b: usize) {
        self.neighbours.entry(a).or_default().insert(b);
        self.neighbours.entry(b).or_default().insert(a);
    }

    fn linked(&self, a: usize, b: usize) -> bool {
        self.neighbours[&a].contains(&b)
    }

    /// BFS distance from `start` to every reachable light.
    fn distances(&self, start: usize) -> HashMap<usize, i64> {
        let mut dist = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            for &n in &self.neighbours[&node] {
                if !dist.contains_key(&n) {
                    dist.insert(n, dist[&node] + 1);
                    queue.push_back(n);
                }
            }
        }
        dist
    }

    /// Unfold the grid into coordinates, up to an unknown flip/rotation.
    ///
    /// Take two adjacent corners A=(0,0) and B=(W-1,0) (the degree-2 lights).
    /// For a light at (x,y): dist(A)=x+y and dist(B)=(W-1-x)+y, so
    /// y=(dA+dB-(W-1))/2 and x=dA-y.
    fn coordinates(&self) -> HashMap<usize, Pos<i64>> {
        let corners: Vec<usize> = self
            .neighbours
            .iter()
            .filter(|(_, n)| n.len() == 2)
            .map(|(&id, _)| id)
            .collect();
        let a = corners[0];
        let da = self.distances(a);
        // The nearest other corner shares a side with `a`.
        let b = *corners
            .iter()
            .filter(|&&c| c != a)
            .min_by_key(|&&c| (da[&c], c))
            .unwrap();
        let db = self.distances(b);
        let side = da[&b];

        self.neighbours
            .keys()
            .map(|&id| {
                let y = (da[&id] + db[&id] - side) / 2;
                (id, Pos::new(da[&id] - y, y))
            })
            .collect()
    }
}

/// Draws the unfolded grid: lights as their IDs, wires as `-` and `|`.
/// The orientation is the arbitrary one from `coordinates`, not the puzzle's.
impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let at: HashMap<Pos<i64>, usize> = self
            .coordinates()
            .into_iter()
            .map(|(id, p)| (p, id))
            .collect();
        let width = self
            .neighbours
            .keys()
            .max()
            .map_or(1, |m| m.to_string().len());
        let max_x = at.keys().map(|p| p.x).max().unwrap_or(0);
        let max_y = at.keys().map(|p| p.y).max().unwrap_or(0);

        // `ch` if the lights at (x,y) and (x+dx,y+dy) are wired together.
        let wire =
            |x, y, dx, dy, ch| match (at.get(&Pos::new(x, y)), at.get(&Pos::new(x + dx, y + dy))) {
                (Some(&a), Some(&b)) if self.linked(a, b) => ch,
                _ => ' ',
            };

        for y in 0..=max_y {
            let (mut lights, mut below) = (String::new(), String::new());
            for x in 0..=max_x {
                match at.get(&Pos::new(x, y)) {
                    Some(id) => lights += &format!("{id:>width$}"),
                    None => lights += &" ".repeat(width),
                }
                lights.push(wire(x, y, 1, 0, '-'));
                below += &format!("{:^width$} ", wire(x, y, 0, 1, '|'));
            }
            writeln!(f, "{}", lights.trim_end())?;
            if y < max_y {
                writeln!(f, "{}", below.trim_end())?;
            }
        }
        Ok(())
    }
}

fn parse_line(input: &mut &str) -> ModalResult<(usize, Vec<usize>)> {
    // `dig` fails with a plain ContextError; lift it to match `separated_digits`.
    let from = dig::<usize>.parse_next(input).map_err(ErrMode::Backtrack)?;
    "-".parse_next(input)?;
    let tos = separated_digits::<usize>(",").parse_next(input)?;
    Ok((from, tos))
}

/// Each line is `from-to[,to...]`: a light and the lights it is wired to.
pub fn parse(data: &str) -> InputType {
    let lines: Vec<(usize, Vec<usize>)> =
        terminated(separated(0.., parse_line, line_ending), multispace0)
            .parse(data)
            .unwrap();

    let mut grid = Grid {
        neighbours: HashMap::new(),
    };
    for (from, tos) in lines {
        for to in tos {
            grid.connect(from, to);
        }
    }
    grid
}

/// The "center" is the node whose farthest node is as close as possible
/// (minimum eccentricity). Distances come from a BFS out of every node, which
/// is fine at this size (about 1.7k nodes, degree <= 4).
pub fn part1(input: InputType) -> OutType {
    *input
        .neighbours
        .keys()
        .min_by_key(|&&n| (input.distances(n).values().max().copied(), n))
        .unwrap()
}

/// The 8 ways to flip and rotate a square grid.
const ORIENTATIONS: [fn(Pos<i64>) -> Pos<i64>; 8] = [
    |p| Pos::new(p.x, p.y),
    |p| Pos::new(-p.x, p.y),
    |p| Pos::new(p.x, -p.y),
    |p| Pos::new(-p.x, -p.y),
    |p| Pos::new(p.y, p.x),
    |p| Pos::new(-p.y, p.x),
    |p| Pos::new(p.y, -p.x),
    |p| Pos::new(-p.y, -p.x),
];

/// Orient the grid so lights 1, 2 and 3 land on `anchors`, and return the
/// position of `target`.
fn place(input: &InputType, anchors: [Pos<i64>; 3], target: usize) -> Pos<i64> {
    let pos = input.coordinates();
    ORIENTATIONS
        .iter()
        .find_map(|orient| {
            let at = |id: usize| orient(pos[&id].clone());
            let shift = at(1).vector_to(&anchors[0]);
            let fits = (1..=3).all(|id| at(id).offset(&shift) == anchors[id - 1]);
            fits.then(|| at(target).offset(&shift))
        })
        .expect("no orientation puts lights 1, 2, 3 on the given coordinates")
}

pub fn part2(input: InputType) -> String {
    let anchors = [Pos::new(47, 30), Pos::new(29, 59), Pos::new(56, 35)];
    let Pos { x, y } = place(&input, anchors, 2026);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use util::{Pos, generate_test};

    const EXAMPLE: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

    #[test]
    fn display_example() {
        println!("{}", parse(EXAMPLE));
    }

    generate_test!(EXAMPLE, 1, 6);

    #[test]
    fn example_2() {
        assert_eq!(
            place(
                &parse(EXAMPLE),
                [Pos::new(11, 20), Pos::new(10, 22), Pos::new(12, 20)],
                7
            ),
            Pos::new(12, 22)
        );
    }

    generate_test! { 2026, 6, 1, 1315}
    generate_test! { 2026, 6, 2, "33,51"}
}
