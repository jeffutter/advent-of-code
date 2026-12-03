type InputType<'a> = &'a str;
type OutType = usize;

const COLOR_LOOKUP: [u8; 122] = {
    let mut arr = [u8::MAX; 122];
    arr[b'r' as usize] = 0;
    arr[b'o' as usize] = 1;
    arr[b'y' as usize] = 2;
    arr[b'g' as usize] = 3;
    arr[b'b' as usize] = 4;
    arr[b'v' as usize] = 5;
    arr
};

pub fn parse(data: &str) -> InputType<'_> {
    data
}

fn color_index(c: u8) -> u8 {
    COLOR_LOOKUP[c as usize]
}

fn step(from: u8, to: u8) -> usize {
    ((to + 5 - from) % 6 + 1) as usize
}

fn score(colors: impl Iterator<Item = u8>) -> OutType {
    let mut from = 0u8;
    let mut total = 0;
    for to in colors.map(color_index) {
        if to == u8::MAX {
            continue;
        }

        total += ((to + 5 - from) % 6 + 1) as usize;
        from = to;
    }

    total
}

pub fn part1(input: InputType) -> OutType {
    score(input.bytes())
}

pub fn part2(input: InputType) -> OutType {
    let mut counts = [0usize; 6];
    for c in input.bytes() {
        let i = color_index(c);
        if i != u8::MAX {
            counts[i as usize] += 1;
        }
    }

    let mut from = 0u8;
    let mut total = 0;
    for to in [0u8, 5, 4, 3, 2, 1] {
        let n = counts[to as usize];
        if n > 0 {
            total += step(from, to) + (n - 1) * 6;
            from = to;
        }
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
