type InputType = Vec<u8>;
type OutType = usize;

const COLORS: &[u8] = b"roygbv";

#[allow(unused_variables)]
pub fn parse(data: &str) -> InputType {
    data.as_bytes().to_vec()
}

fn ring_after(pos: usize) -> impl Iterator<Item = usize> {
    (0..COLORS.len()).cycle().skip(pos + 1).take(COLORS.len())
}

fn color_index(c: u8) -> Option<usize> {
    COLORS.iter().position(|&x| x == c)
}

pub fn part1(input: InputType) -> OutType {
    let mut from = 0;
    let mut total = 0;
    for to in input.into_iter().filter_map(color_index) {
        total += ring_after(from).position(|i| i == to).unwrap() + 1;
        from = to;
    }

    total
}

pub fn part2(input: InputType) -> OutType {
    let mut counts = [0usize; COLORS.len()];
    for i in input.into_iter().filter_map(color_index) {
        counts[i] += 1;
    }

    let mut pos = 0;
    let mut total = 0;
    for _ in 0..counts.iter().sum::<usize>() {
        let (steps, next) = ring_after(pos)
            .enumerate()
            .filter(|&(_, i)| counts[i] > 0)
            .last()
            .unwrap();
        pos = next;
        counts[pos] -= 1;
        total += steps + 1;
    }

    total
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    #[test]
    fn part1_examples() {
        for (p, want) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            assert_eq!(part1(parse(p)), want, "{p}");
        }
    }

    #[test]
    fn part2_examples() {
        for (p, want) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(part2(parse(p)), want, "{p}");
        }
    }

    generate_test! { 2026, 2, 1, 3665}
    generate_test! { 2026, 2, 2, 6031}
}
