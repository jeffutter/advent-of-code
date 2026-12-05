use std::{
    fmt::{Display, Write},
    iter,
};

use itertools::Itertools;

type InputType<'a> = Box<dyn Iterator<Item = Barcode> + 'a>;
type OutType = usize;

const COLORS: [BarcodeByte; 6] = [
    BarcodeByte(b'r'),
    BarcodeByte(b'o'),
    BarcodeByte(b'y'),
    BarcodeByte(b'g'),
    BarcodeByte(b'b'),
    BarcodeByte(b'v'),
];

#[derive(Clone, Debug)]
pub struct BarcodeByte(u8);
#[derive(Clone, Debug)]
pub struct Barcode(Vec<BarcodeByte>);

impl BarcodeByte {
    fn new(u: &u8) -> Self {
        BarcodeByte(*u)
    }

    fn is_unknown(&self) -> bool {
        self.0 == b'?'
    }
}

impl PartialEq for BarcodeByte {
    fn eq(&self, other: &Self) -> bool {
        if self.0 == b'?' {
            return true;
        }
        if other.0 == b'?' {
            return true;
        }
        self.0 == other.0
    }
}

impl Display for BarcodeByte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(self.0 as char)
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char('|')?;
        for bcb in self.iter() {
            f.write_char(bcb.0 as char)?;
        }
        f.write_char('|')
    }
}

impl FromIterator<BarcodeByte> for Barcode {
    fn from_iter<T: IntoIterator<Item = BarcodeByte>>(iter: T) -> Self {
        Barcode(iter.into_iter().collect())
    }
}

impl PartialEq for Barcode {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Barcode {
    fn new(s: &str) -> Barcode {
        Barcode(s.as_bytes().iter().map(BarcodeByte::new).collect())
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, BarcodeByte> {
        self.0.iter()
    }

    /// Shortest prefix that, repeated, matches the whole barcode. `?` matches
    /// anything, so a period `p` works iff every residue class `i mod p`
    /// contains at most one distinct known color.
    fn min_prefix(&self) -> Option<Barcode> {
        let len = self.len();
        (1..=len).find_map(|p| {
            let mut slots: Vec<Option<BarcodeByte>> = vec![None; p];
            for (i, b) in self.iter().enumerate() {
                if b.is_unknown() {
                    continue;
                }
                match slots[i % p] {
                    None => slots[i % p] = Some(b.clone()),
                    Some(ref c) if c != b => return None,
                    _ => {}
                }
            }
            Some(
                slots
                    .iter()
                    .enumerate()
                    .map(|(i, s)| s.clone().unwrap_or(self.0[i].clone()))
                    .collect(),
            )
        })
    }
}

pub fn parse(data: &str) -> InputType<'_> {
    Box::new(data.lines().map(Barcode::new))
}

pub fn part1(input: InputType) -> OutType {
    let mut total = 0;

    for barcode in input {
        let found = barcode.min_prefix().unwrap().len();
        total += found;
    }

    total
}

#[allow(unused_variables)]
pub fn part2(input: InputType) -> OutType {
    let big = input.into_iter().flat_map(|x| x.0).collect::<Barcode>();

    part1(Box::new(iter::once(big)))
}

#[cfg(test)]
mod tests {
    use util::generate_test;

    const EXAMPLE: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"#;

    generate_test!(EXAMPLE, 1, 16);

    generate_test!(
        r#"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"#,
        2,
        16
    );

    generate_test! { 2026, 4, 1, 8064}
    generate_test! { 2026, 4, 2, 1640}
}
