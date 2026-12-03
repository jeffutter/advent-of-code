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

const SPARSE_LOOKUP: [u8; 122] = {
    let mut arr = [0; 122];
    arr[b'r' as usize] = 1;
    arr[b'o' as usize] = 6;
    arr[b'y' as usize] = 5;
    arr[b'g' as usize] = 4;
    arr[b'b' as usize] = 3;
    arr[b'v' as usize] = 2;
    arr
};

pub fn parse(data: &str) -> InputType<'_> {
    data
}

fn ring_after(pos: u8) -> impl Iterator<Item = usize> {
    (0..6).cycle().skip((pos as usize) + 1).take(6)
}

fn color_index(c: u8) -> u8 {
    COLOR_LOOKUP[c as usize]
}

fn distance_sort_key(c: &u8) -> u8 {
    SPARSE_LOOKUP[*c as usize]
}

fn score(colors: impl Iterator<Item = u8>) -> OutType {
    let mut from = 0u8;
    let mut total = 0;
    for to in colors.map(color_index) {
        if to == u8::MAX {
            continue;
        }
        total += (ring_after(from).position(|i| i == to as usize).unwrap()) + 1;
        from = to;
    }

    total
}

pub fn part1(input: InputType) -> OutType {
    score(input.bytes())
}

pub fn part2(input: InputType) -> OutType {
    let mut bytes = input.as_bytes().to_vec();
    bytes.sort_by_key(distance_sort_key);
    score(bytes.into_iter())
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
