use bitvec_simd::BitVec;
use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::US::Eastern;
use num_traits::AsPrimitive;
use std::borrow::Borrow;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fmt::{Debug, Display};
use std::fs;
use std::fs::File;
use std::hash::Hash;
use std::io::Write as _;
use std::marker::PhantomData;
use std::ops::RangeBounds;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    N,
    E,
    S,
    W,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction8 {
    NW,
    N,
    NE,
    E,
    W,
    SW,
    S,
    SE,
}

impl Direction8 {
    pub fn all() -> impl Iterator<Item = &'static Direction8> {
        [
            Direction8::NW,
            Direction8::N,
            Direction8::NE,
            Direction8::E,
            Direction8::W,
            Direction8::SW,
            Direction8::S,
            Direction8::SE,
        ]
        .iter()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction3D {
    N,
    E,
    S,
    W,
    I,
    O,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pos<T>
where
    T: Display,
{
    pub x: T,
    pub y: T,
}

impl<T> Pos<T>
where
    T: Display,
{
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Vector<T> {
    pub x: T,
    pub y: T,
}

impl<T> Vector<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Vector<T>
where
    T: Copy + num_traits::Signed,
{
    /// The two vectors of equal length at 90 degrees to this one, one pointing to
    /// each side.
    pub fn perpendiculars(&self) -> [Self; 2] {
        [Self::new(-self.y, self.x), Self::new(self.y, -self.x)]
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Square<T>
where
    T: Copy
        + Display
        + num_traits::NumCast
        + num_traits::Signed
        + std::cmp::PartialOrd
        + std::ops::Add<T, Output = T>
        + std::ops::Sub<T, Output = T>,
{
    pub p1: Pos<T>,
    pub p2: Pos<T>,
    pub p3: Pos<T>,
    pub p4: Pos<T>,
}

impl<T> Square<T>
where
    T: Copy
        + Display
        + num_traits::NumCast
        + num_traits::Signed
        + std::cmp::PartialOrd
        + std::ops::Add<T, Output = T>
        + std::ops::Sub<T, Output = T>,
    Pos<T>: Ord,
{
    pub fn new(p1: Pos<T>, p2: Pos<T>, p3: Pos<T>, p4: Pos<T>) -> Option<Self> {
        if p1 == p2 || p1 == p3 || p1 == p4 || p2 == p3 || p2 == p4 || p3 == p4 {
            return None;
        }

        let mut ps = [p1, p2, p3, p4];
        ps.sort();

        if !(ps[0].manhattan_distance(&ps[1]) == ps[1].manhattan_distance(&ps[3])
            && ps[1].manhattan_distance(&ps[3]) == ps[3].manhattan_distance(&ps[2])
            && ps[3].manhattan_distance(&ps[2]) == ps[2].manhattan_distance(&ps[0]))
        {
            return None;
        }

        Some(Self {
            p1: ps[0].clone(),
            p2: ps[1].clone(),
            p3: ps[2].clone(),
            p4: ps[3].clone(),
        })
    }
}

pub trait AbsDiff<I, O> {
    fn abs_diff(&self, other: I) -> O;
}

impl AbsDiff<usize, usize> for usize {
    fn abs_diff(&self, other: usize) -> usize {
        usize::abs_diff(*self, other)
    }
}

impl AbsDiff<u32, u32> for u32 {
    fn abs_diff(&self, other: u32) -> u32 {
        u32::abs_diff(*self, other)
    }
}

impl AbsDiff<u16, u16> for u16 {
    fn abs_diff(&self, other: u16) -> u16 {
        u16::abs_diff(*self, other)
    }
}

impl AbsDiff<u8, u8> for u8 {
    fn abs_diff(&self, other: u8) -> u8 {
        u8::abs_diff(*self, other)
    }
}

impl<T> Pos<T>
where
    T: Copy + Display + num_traits::Unsigned + AbsDiff<T, T>,
{
    pub fn manhattan_distance_unsigned(&self, other: &Pos<T>) -> T {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

impl<T> Pos<T>
where
    T: Copy
        + Display
        + num_traits::NumCast
        + num_traits::ops::checked::CheckedAdd
        + num_traits::ops::checked::CheckedSub
        + std::cmp::PartialEq
        + std::ops::Add<T, Output = T>
        + std::ops::Sub<T, Output = T>,
{
    pub fn successors_4_unsigned(&self) -> Vec<Self> {
        let &Self { x, y } = self;
        let one: T = num_traits::cast(1).unwrap();
        let zero: T = num_traits::cast(0).unwrap();
        match (x, y) {
            (x, y) if x == zero && y == zero => {
                vec![Self::new(x + one, y), Self::new(x, y + one)]
            }
            (x, _) if x == zero => vec![
                Self::new(x + one, y),
                Self::new(x, y - one),
                Self::new(x, y + one),
            ],
            (_, y) if y == zero => vec![
                Self::new(x - one, y),
                Self::new(x + one, y),
                Self::new(x, y + one),
            ],
            (_, _) => vec![
                Self::new(x - one, y),
                Self::new(x + one, y),
                Self::new(x, y - one),
                Self::new(x, y + one),
            ],
        }
    }

    pub fn successors_8_unsigned(&self) -> Vec<Self> {
        let &Self { x, y } = self;
        let one: T = num_traits::cast(1).unwrap();
        let zero: T = num_traits::cast(0).unwrap();
        match (x, y) {
            (x, y) if x == zero && y == zero => vec![
                Self::new(x + one, y),
                Self::new(x, y + one),
                Self::new(x + one, y + one),
            ],
            (x, _) if x == zero => vec![
                Self::new(x, y - one),
                Self::new(x + one, y - one),
                Self::new(x + one, y),
                Self::new(x, y + one),
                Self::new(x + one, y + one),
            ],
            (_, y) if y == zero => vec![
                Self::new(x - one, y),
                Self::new(x + one, y),
                Self::new(x - one, y + one),
                Self::new(x, y + one),
                Self::new(x + one, y + one),
            ],
            (_, _) => vec![
                Self::new(x - one, y - one),
                Self::new(x, y - one),
                Self::new(x + one, y - one),
                Self::new(x - one, y),
                Self::new(x + one, y),
                Self::new(x - one, y + one),
                Self::new(x, y + one),
                Self::new(x + one, y + one),
            ],
        }
    }

    pub fn translate(&self, direction: &Direction) -> Option<Self> {
        self.translate_n(direction, 1)
    }

    pub fn translate8(&self, direction: &Direction8) -> Option<Self> {
        match direction {
            Direction8::NW => self
                .translate(&Direction::N)
                .and_then(|p| p.translate(&Direction::W)),
            Direction8::N => self.translate(&Direction::N),
            Direction8::NE => self
                .translate(&Direction::N)
                .and_then(|p| p.translate(&Direction::E)),
            Direction8::E => self.translate(&Direction::E),
            Direction8::W => self.translate(&Direction::W),
            Direction8::SW => self
                .translate(&Direction::S)
                .and_then(|p| p.translate(&Direction::W)),
            Direction8::S => self.translate(&Direction::S),
            Direction8::SE => self
                .translate(&Direction::S)
                .and_then(|p| p.translate(&Direction::E)),
        }
    }

    pub fn translate_n(&self, direction: &Direction, n: usize) -> Option<Self> {
        let (x, y) = match direction {
            Direction::N => (
                self.x,
                self.y.checked_sub(&num_traits::cast::<usize, T>(n)?)?,
            ),
            Direction::E => (
                self.x.checked_add(&num_traits::cast::<usize, T>(n)?)?,
                self.y,
            ),
            Direction::S => (
                self.x,
                self.y.checked_add(&num_traits::cast::<usize, T>(n)?)?,
            ),
            Direction::W => (
                self.x.checked_sub(&num_traits::cast::<usize, T>(n)?)?,
                self.y,
            ),
        };

        Some(Self { x, y })
    }
}

impl<T> Pos<T>
where
    T: Copy
        + Display
        + num_traits::NumCast
        + num_traits::Signed
        + std::cmp::PartialOrd
        + std::ops::Add<T, Output = T>
        + std::ops::Sub<T, Output = T>,
{
    pub fn manhattan_distance(&self, other: &Self) -> T {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// The vector that moves `self` onto `other`.
    pub fn vector_to(&self, other: &Self) -> Vector<T> {
        Vector::new(other.x - self.x, other.y - self.y)
    }

    /// The point reached by moving this one along `by`.
    pub fn offset(&self, by: &Vector<T>) -> Self {
        Self::new(self.x + by.x, self.y + by.y)
    }

    pub fn distance(&self, other: &Self) -> f64 {
        let self_x: f64 = num_traits::cast(self.x).unwrap();
        let self_y: f64 = num_traits::cast(self.y).unwrap();
        let other_x: f64 = num_traits::cast(other.y).unwrap();
        let other_y: f64 = num_traits::cast(other.y).unwrap();

        ((other_x - self_x).abs().powi(2) + (other_y - self_y).abs().powi(2)).sqrt()
    }

    pub fn successors_4(&self) -> Vec<Self> {
        let &Self { x, y } = self;
        let one: T = num_traits::cast(1).unwrap();
        vec![
            Self::new(x - one, y),
            Self::new(x + one, y),
            Self::new(x, y - one),
            Self::new(x, y + one),
        ]
    }

    pub fn successors_8(&self) -> Vec<Self> {
        let &Self { x, y } = self;
        let one: T = num_traits::cast(1).unwrap();
        vec![
            Self::new(x - one, y - one),
            Self::new(x, y - one),
            Self::new(x + one, y - one),
            Self::new(x - one, y),
            Self::new(x + one, y),
            Self::new(x - one, y + one),
            Self::new(x, y + one),
            Self::new(x + one, y + one),
        ]
    }

    pub fn contained_by(&self, min: &Self, max: &Self) -> bool {
        self.x >= min.x && self.x <= max.x && self.y >= min.y && self.y <= max.y
    }
}

impl<T> Debug for Pos<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("({},{})", self.x, self.y))
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rect<T>
where
    T: Copy + Display,
{
    pub min: Pos<T>,
    pub max: Pos<T>,
}

impl<T> Rect<T>
where
    T: Copy
        + Display
        + Ord
        + num_traits::NumCast
        + num_traits::ops::checked::CheckedSub
        + num_traits::ops::checked::CheckedAdd
        + num_traits::ops::checked::CheckedMul
        + AbsDiff<T, T>,
{
    pub fn new(min: Pos<T>, max: Pos<T>) -> Self {
        Self { min, max }
    }

    /// Create a rectangle from any two corner points, automatically sorting them
    /// to ensure min and max are correctly assigned
    pub fn from_corners(p1: Pos<T>, p2: Pos<T>) -> Self {
        Self {
            min: Pos::new(Ord::min(p1.x, p2.x), Ord::min(p1.y, p2.y)),
            max: Pos::new(Ord::max(p1.x, p2.x), Ord::max(p1.y, p2.y)),
        }
    }

    pub fn intersect(&self, other: &Self) -> bool {
        self.max_x() >= other.min_x()
            && self.min_x() <= other.max_x()
            && self.max_y() >= other.min_y()
            && self.min_y() <= other.max_y()
    }

    pub fn y_range(&self) -> impl RangeBounds<T> {
        self.min_y()..=self.max_y()
    }

    pub fn x_range(&self) -> impl RangeBounds<T> {
        self.min_x()..=self.max_x()
    }

    pub fn collision(&self, other: &Self) -> bool {
        let overlap_x = other.x_range().contains(&self.min_x())
            || other.x_range().contains(&self.max_x())
            || self.x_range().contains(&other.min_x())
            || self.x_range().contains(&other.max_x());

        let overlap_y = other.y_range().contains(&self.min_y())
            || other.y_range().contains(&self.max_y())
            || self.y_range().contains(&other.min_y())
            || self.y_range().contains(&other.max_y());

        overlap_x && overlap_y
    }

    pub fn max_x(&self) -> T {
        Ord::max(self.min.x, self.max.x)
    }

    pub fn min_x(&self) -> T {
        Ord::min(self.min.x, self.max.x)
    }

    pub fn max_y(&self) -> T {
        Ord::max(self.min.y, self.max.y)
    }

    pub fn min_y(&self) -> T {
        Ord::min(self.min.y, self.max.y)
    }

    pub fn translate(&self, direction: &Direction) -> Option<Self> {
        self.translate_n(direction, 1)
    }

    pub fn translate_n(&self, direction: &Direction, n: usize) -> Option<Self> {
        let min = self.min.translate_n(direction, n)?;
        let max = self.max.translate_n(direction, n)?;
        Some(Self::new(min, max))
    }

    /// Check if a point is strictly inside the rectangle (not on boundary)
    pub fn contains_strict(&self, point: &Pos<T>) -> bool {
        point.x > self.min_x()
            && point.x < self.max_x()
            && point.y > self.min_y()
            && point.y < self.max_y()
    }

    /// Assumes p1 and p2 form either a horizontal or vertical segment.
    pub fn segment_intersects_interior(&self, p1: &Pos<T>, p2: &Pos<T>) -> bool {
        let seg_min_x = Ord::min(p1.x, p2.x);
        let seg_max_x = Ord::max(p1.x, p2.x);
        let seg_min_y = Ord::min(p1.y, p2.y);
        let seg_max_y = Ord::max(p1.y, p2.y);

        // Check if segment bounding box intersects rectangle interior
        if seg_max_x < self.min_x()
            || seg_min_x > self.max_x()
            || seg_max_y < self.min_y()
            || seg_min_y > self.max_y()
        {
            return false;
        }

        // If segment is vertical
        if p1.x == p2.x {
            let x = p1.x;
            // Segment passes through interior if x is strictly inside rect and segment crosses y-range
            if x > self.min_x()
                && x < self.max_x()
                && seg_max_y > self.min_y()
                && seg_min_y < self.max_y()
            {
                return true;
            }
        }
        // If segment is horizontal
        else if p1.y == p2.y {
            let y = p1.y;
            // Segment passes through interior if y is strictly inside rect and segment crosses x-range
            if y > self.min_y()
                && y < self.max_y()
                && seg_max_x > self.min_x()
                && seg_min_x < self.max_x()
            {
                return true;
            }
        }

        false
    }

    /// Get all four corners of the rectangle
    pub fn corners(&self) -> [Pos<T>; 4] {
        [
            self.min.clone(),
            Pos::new(self.max_x(), self.min_y()),
            Pos::new(self.min_x(), self.max_y()),
            self.max.clone(),
        ]
    }

    /// Calculate the area of the rectangle (width * height)
    pub fn area(&self) -> T {
        let one: T = num_traits::cast(1).unwrap();
        let width = self.max_x().abs_diff(self.min_x()) + one;
        let height = self.max_y().abs_diff(self.min_y()) + one;
        width.checked_mul(&height).expect("Rectangle area overflow")
    }
}

impl<T> Debug for Rect<T>
where
    T: Display + Copy,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("[{:?}, {:?}]", self.min, self.max))
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point3<T>
where
    T: Display,
{
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Point3<T>
where
    T: Display
        + Copy
        + num_traits::NumCast
        + num_traits::ops::checked::CheckedSub
        + num_traits::ops::checked::CheckedAdd
        + num_traits::ops::checked::CheckedMul
        + AbsDiff<T, T>,
{
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }

    pub fn translate(&self, direction: &Direction3D) -> Option<Self> {
        self.translate_n(direction, 1)
    }

    pub fn translate_n(&self, direction: &Direction3D, n: usize) -> Option<Self> {
        let (x, y, z) = match direction {
            Direction3D::N => (
                self.x,
                self.y.checked_sub(&num_traits::cast::<usize, T>(n)?)?,
                self.z,
            ),
            Direction3D::S => (
                self.x,
                self.y.checked_add(&num_traits::cast::<usize, T>(n)?)?,
                self.z,
            ),
            Direction3D::W => (
                self.x.checked_sub(&num_traits::cast::<usize, T>(n)?)?,
                self.y,
                self.z,
            ),
            Direction3D::E => (
                self.x.checked_add(&num_traits::cast::<usize, T>(n)?)?,
                self.y,
                self.z,
            ),
            Direction3D::I => (
                self.x,
                self.y,
                self.z.checked_add(&num_traits::cast::<usize, T>(n)?)?,
            ),
            Direction3D::O => (
                self.x,
                self.y,
                self.z.checked_sub(&num_traits::cast::<usize, T>(n)?)?,
            ),
        };

        Some(Self::new(x, y, z))
    }

    pub fn straight_line_distance(&self, other: &Point3<T>) -> Option<f32> {
        // let dx = self.x - other.x;
        // let dy = self.y - other.y;
        // let dz = self.z - other.z;
        //
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);
        let dz = self.z.abs_diff(other.z);

        let x1 = dx.checked_mul(&dx)?;
        let y1 = dy.checked_mul(&dy)?;
        let z1 = dz.checked_mul(&dz)?;

        let r = x1.checked_add(&y1).and_then(|res| res.checked_add(&z1))?;
        let rf: f32 = num_traits::cast(r)?;

        Some(rf.sqrt())
    }
}

impl<T> Debug for Point3<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("({},{},{})", self.x, self.y, self.z))
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cube<T>
where
    T: Copy + Display,
{
    pub min: Point3<T>,
    pub max: Point3<T>,
}

impl<T> Cube<T>
where
    T: Copy
        + Display
        + Ord
        + num_traits::NumCast
        + num_traits::ops::checked::CheckedSub
        + num_traits::ops::checked::CheckedAdd
        + num_traits::ops::checked::CheckedMul
        + AbsDiff<T, T>,
{
    pub fn new(min: Point3<T>, max: Point3<T>) -> Self {
        Self { min, max }
    }

    pub fn intersect(&self, other: &Self) -> bool {
        self.max_x() >= other.min_x()
            && self.min_x() <= other.max_x()
            && self.max_y() >= other.min_y()
            && self.min_y() <= other.max_y()
            && self.max_z() >= other.min_z()
            && self.min_z() <= other.max_z()
    }

    pub fn z_range(&self) -> impl RangeBounds<T> {
        self.min_z()..=self.max_z()
    }

    pub fn y_range(&self) -> impl RangeBounds<T> {
        self.min_y()..=self.max_y()
    }

    pub fn x_range(&self) -> impl RangeBounds<T> {
        self.min_x()..=self.max_x()
    }

    pub fn collision(&self, other: &Self) -> bool {
        let overlap_z = other.z_range().contains(&self.min_z())
            || other.z_range().contains(&self.max_z())
            || self.z_range().contains(&other.min_z())
            || self.z_range().contains(&other.max_z());

        let overlap_x = other.x_range().contains(&self.min_x())
            || other.x_range().contains(&self.max_x())
            || self.x_range().contains(&other.min_x())
            || self.x_range().contains(&other.max_x());

        let overlap_y = other.y_range().contains(&self.min_y())
            || other.y_range().contains(&self.max_y())
            || self.y_range().contains(&other.min_y())
            || self.y_range().contains(&other.max_y());

        overlap_z && overlap_x && overlap_y
    }

    pub fn max_x(&self) -> T {
        Ord::max(self.min.x, self.max.x)
    }

    pub fn min_x(&self) -> T {
        Ord::min(self.min.x, self.max.x)
    }

    pub fn max_y(&self) -> T {
        Ord::max(self.min.y, self.max.y)
    }

    pub fn min_y(&self) -> T {
        Ord::min(self.min.y, self.max.y)
    }

    pub fn max_z(&self) -> T {
        Ord::max(self.min.z, self.max.z)
    }

    pub fn min_z(&self) -> T {
        Ord::min(self.min.z, self.max.z)
    }

    pub fn translate(&self, direction: &Direction3D) -> Option<Self> {
        self.translate_n(direction, 1)
    }

    pub fn translate_n(&self, direction: &Direction3D, n: usize) -> Option<Self> {
        let min = self.min.translate_n(direction, n)?;
        let max = self.max.translate_n(direction, n)?;
        Some(Self::new(min, max))
    }
}

impl<T> Debug for Cube<T>
where
    T: Display + Copy,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("[{:?}, {:?}]", self.min, self.max))
    }
}

#[derive(Clone, PartialEq)]
pub struct BitMap<T> {
    pub cols: Vec<BitVec>,
    phantom: PhantomData<T>,
    pub width: usize,
    pub height: usize,
}

impl<T> BitMap<T>
where
    T: Display + AsPrimitive<usize> + std::convert::TryFrom<usize>,
{
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            cols: vec![BitVec::zeros(height); width],
            width,
            height,
            phantom: PhantomData,
        }
    }

    pub fn contains(&self, &Pos { x, y }: &Pos<T>) -> bool {
        let y = y.as_();
        let x = x.as_();

        if let Some(col) = self.cols.get(x) {
            return col.get(y).unwrap_or(false);
        }

        false
    }

    pub fn insert(&mut self, &Pos { x, y }: &Pos<T>) {
        let y = y.as_();
        let x = x.as_();

        if let Some(col) = self.cols.get_mut(x) {
            col.set(y, true);
        }
    }

    pub fn remove(&mut self, &Pos { x, y }: &Pos<T>) {
        let y = y.as_();
        let x = x.as_();

        if let Some(col) = self.cols.get_mut(x) {
            col.set(y, false)
        }
    }

    pub fn len(&self) -> usize {
        self.cols.iter().map(|col| col.count_ones()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.cols.iter().all(|col| col.is_empty())
    }

    pub fn iter(&self) -> impl Iterator<Item = Pos<T>> + Clone
    where
        <T as std::convert::TryFrom<usize>>::Error: std::fmt::Debug,
    {
        self.cols
            .clone()
            .into_iter()
            .enumerate()
            .flat_map(|(x, bvec)| {
                bvec.into_usizes()
                    .into_iter()
                    .map(move |y| Pos::new(x.try_into().unwrap(), y.try_into().unwrap()))
            })
    }

    pub fn from_iter<I, P>(iter: I, width: usize, height: usize) -> Self
    where
        I: Iterator<Item = P>,
        P: Borrow<Pos<T>>,
    {
        let mut bitmap = BitMap::new(width, height);
        for p in iter {
            bitmap.insert(p.borrow());
        }
        bitmap
    }
}

impl<T> Debug for BitMap<T>
where
    T: Display + AsPrimitive<usize> + std::convert::From<usize>,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let point: Pos<T> = Pos::new(x.into(), y.into());
                if self.contains(&point) {
                    f.write_char('x')?;
                } else {
                    f.write_char('.')?;
                }
            }
            f.write_char('\n')?;
        }

        Ok(())
    }
}

/// A sparse, unbounded counterpart to [`BitMap`]: points can be anywhere,
/// including negative coordinates, and no size is declared up front.
#[derive(Clone, PartialEq, Eq)]
pub struct Grid<T>
where
    T: Display + Eq + Hash,
{
    points: HashSet<Pos<T>>,
}

impl<T> Grid<T>
where
    T: num_traits::PrimInt + Display + Hash,
{
    pub fn new() -> Self {
        Self {
            points: HashSet::new(),
        }
    }

    pub fn contains(&self, pos: &Pos<T>) -> bool {
        self.points.contains(pos)
    }

    pub fn insert(&mut self, pos: &Pos<T>) {
        self.points.insert(pos.clone());
    }

    pub fn remove(&mut self, pos: &Pos<T>) {
        self.points.remove(pos);
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Iterates in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = Pos<T>> + Clone {
        self.points.iter().cloned()
    }

    /// The smallest rectangle holding every point, or `None` if there are no
    /// points. Scans all points, so avoid calling it in a hot loop.
    pub fn bounds(&self) -> Option<Rect<T>> {
        let first = self.points.iter().next()?.clone();
        let (min, max) = self
            .points
            .iter()
            .fold((first.clone(), first), |(min, max), p| {
                (
                    Pos::new(min.x.min(p.x), min.y.min(p.y)),
                    Pos::new(max.x.max(p.x), max.y.max(p.y)),
                )
            });

        Some(Rect { min, max })
    }

    /// Columns spanned by [`Self::bounds`].
    pub fn width(&self) -> usize {
        self.bounds().map_or(0, |b| span(b.min.x, b.max.x))
    }

    /// Rows spanned by [`Self::bounds`].
    pub fn height(&self) -> usize {
        self.bounds().map_or(0, |b| span(b.min.y, b.max.y))
    }
}

/// How many integers lie in `min..=max`.
fn span<T: num_traits::PrimInt>(min: T, max: T) -> usize {
    (max.to_i128().unwrap() - min.to_i128().unwrap() + 1)
        .try_into()
        .unwrap()
}

impl<T> Default for Grid<T>
where
    T: num_traits::PrimInt + Display + Hash,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<T, P> FromIterator<P> for Grid<T>
where
    T: num_traits::PrimInt + Display + Hash,
    P: Borrow<Pos<T>>,
{
    fn from_iter<I: IntoIterator<Item = P>>(iter: I) -> Self {
        Self {
            points: iter.into_iter().map(|p| p.borrow().clone()).collect(),
        }
    }
}

/// Draws the area inside [`Grid::bounds`], so the top left character is the
/// minimum corner rather than the origin.
impl<T> Debug for Grid<T>
where
    T: num_traits::PrimInt + Display + Hash,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Some(Rect { min, max }) = self.bounds() else {
            return Ok(());
        };
        // Step in i128 so that a bound at T::MAX cannot overflow.
        let range =
            |a: T, b: T| (a.to_i128().unwrap()..=b.to_i128().unwrap()).map(|v| T::from(v).unwrap());

        for y in range(min.y, max.y) {
            for x in range(min.x, max.x) {
                f.write_char(if self.contains(&Pos::new(x, y)) {
                    'x'
                } else {
                    '.'
                })?;
            }
            f.write_char('\n')?;
        }

        Ok(())
    }
}

/// The event this workspace solves.
pub const YEAR: i32 = 2026;

pub fn read_input(year: i32, day: u32) -> String {
    let utc_now: DateTime<Utc> = chrono::Utc::now();
    let start = Eastern.with_ymd_and_hms(year, 12, day, 0, 0, 0).unwrap();

    if start >= utc_now {
        panic!("It's not time yet, can't fetch: {}", day);
    }

    let workspace_root = std::env!("CARGO_WORKSPACE_DIR");

    let file = Path::new(&workspace_root)
        .join(year.to_string())
        .join(format!("inputs/day{:0>2}", day));

    let cookie = Path::new(&workspace_root)
        .join(year.to_string())
        .join("cookie");

    if !file.exists() {
        let session_cookie = fs::read_to_string(cookie).expect("Cookie Not Found");

        let url = format!("https://adventofcode.com/{:0>4}/day/{}/input", year, day);

        let mut response = ureq::agent()
            .get(&url)
            .header("Cookie", &format!("session={}", session_cookie.trim()))
            .call()
            .unwrap();

        let body = response.body_mut().read_to_string().unwrap();

        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        let mut writer = File::create(&file).unwrap();
        write!(writer, "{}", body).unwrap();
    }

    std::fs::read_to_string(&file).unwrap()
}

pub extern crate num_format;

/// Builds the runner: no argument runs the latest day, a number runs that day,
/// and `all` runs every day. Timings cover parsing and solving, not reading
/// (or downloading) the input.
#[macro_export]
macro_rules! generate_main {
    ($($mod_name:ident)*) => {
        use util;
        use std::time::{Duration, Instant};
        use $crate::num_format::{Locale, ToFormattedString};

        fn measure_time<T, F: FnOnce() -> T>(func: F) -> (T, Duration) {
            let start = Instant::now();
            let res = func();
            let duration = start.elapsed();
            (res, duration)
        }

        fn format_duration(d: Duration) -> String {
            let micros = d.as_micros();
            if micros < 1_000 {
                format!("{}μs", micros)
            } else if micros < 1_000_000 {
                format!("{:.2}ms", micros as f64 / 1_000.0)
            } else {
                format!("{:.2}s", micros as f64 / 1_000_000.0)
            }
        }

        $(
            use $mod_name;
        )*

        fn main() {
            let days: &[(u32, fn())] = &[
                $((
                    stringify!($mod_name).trim_start_matches("day").parse::<u32>().unwrap(),
                    || {
                        let day_s = stringify!($mod_name).trim_start_matches("day");
                        let day = day_s.parse::<u32>().unwrap();
                        let input = util::read_input(util::YEAR, day);

                        for part in 1..=2 {
                            let (parsed, parse_duration) = measure_time(|| $mod_name::parse(&input));
                            let (res, solve_duration) = measure_time(move || {
                                if part == 1 {
                                    $mod_name::part1(parsed).to_string()
                                } else {
                                    $mod_name::part2(parsed).to_string()
                                }
                            });
                            println!(
                                "Day{:0>2} part{} = {}\t\tparse: {: >9}  solve: {: >9}  total: {: >9}",
                                day,
                                part,
                                res,
                                format_duration(parse_duration),
                                format_duration(solve_duration),
                                format_duration(parse_duration + solve_duration)
                                                        );
                        }
                    },
                ),)*
            ];

            let args: Vec<String> = std::env::args().skip(1).collect();
            let selected = match args.as_slice() {
                [] => &days[days.len().saturating_sub(1)..],
                [all] if all == "all" => days,
                [number] => number
                    .parse::<u32>()
                    .ok()
                    .and_then(|n| days.iter().position(|(day, _)| *day == n))
                    .map(|i| &days[i..=i])
                    .unwrap_or_else(|| {
                        eprintln!("No solution for day '{}'", number);
                        std::process::exit(1);
                    }),
                _ => {
                    eprintln!("Usage: aoc [DAY | all]");
                    std::process::exit(1);
                }
            };

            for (_, run) in selected {
                run();
            }
        }
    };
}

pub extern crate paste;

#[macro_export]
macro_rules! generate_test {
    ($input:expr, $part:expr, $result:expr) => {
        $crate::paste::item! {
            use super::*;

            #[test]
            fn [<example_ $part>]() {
                let data = parse($input);
                assert_eq!([<part $part>](data), $result)
            }

        }
    };

    ($year:expr, $day:expr, $part:expr, $result:expr) => {
        $crate::paste::item! {
            use super::*;

            #[test]
            fn [<test_ $part>]() {
                let input = util::read_input($year, $day);
                let data = parse(&input);
                assert_eq!([<part $part>](data), $result)
            }

        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitmap_remove() {
        let mut bm = BitMap::new(10, 10);
        let pos = Pos::new(5, 5);
        bm.insert(&pos);
        assert!(bm.contains(&pos));
        bm.remove(&pos);
        assert!(!bm.contains(&pos));
        assert!(!bm.contains(&pos));
    }

    #[test]
    fn grid_insert_remove() {
        let mut grid = Grid::new();
        let pos = Pos::new(-5, 5);
        grid.insert(&pos);
        grid.insert(&pos);
        assert!(grid.contains(&pos));
        assert_eq!(grid.len(), 1);
        grid.remove(&pos);
        assert!(!grid.contains(&pos));
        assert!(grid.is_empty());
        assert_eq!(grid.bounds(), None);
        assert_eq!((grid.width(), grid.height()), (0, 0));
        assert_eq!(format!("{:?}", grid), "");
    }

    #[test]
    fn grid_draws_its_bounds() {
        let grid: Grid<i32> = [Pos::new(-1, -1), Pos::new(2, 0)].iter().collect();
        assert_eq!((grid.width(), grid.height()), (4, 2));
        assert_eq!(format!("{:?}", grid), "x...\n...x\n");
    }

    #[test]
    fn grid_draws_at_type_limit() {
        let grid: Grid<u8> = [Pos::new(254, 255), Pos::new(255, 255)]
            .into_iter()
            .collect();
        assert_eq!(format!("{:?}", grid), "xx\n");
    }

    use proptest::prelude::*;

    proptest! {
        #[test]
        fn bitmap_iter(
            ps in prop::collection::hash_set((0usize..1000usize, 0usize..1000usize).prop_map(|p|
                Pos::new(p.0, p.1)
            ), 0..1000)) {
            let mut bm = BitMap::new(1000, 1000);

            for p in ps.iter() {
                bm.insert(p);
            }

            for p in ps.iter() {
                assert!(bm.contains(p));
            }

            assert_eq!(bm.iter().count(), ps.len());

            for p in bm.iter() {
                assert!(ps.contains(&p));
            }
        }
    }
}
