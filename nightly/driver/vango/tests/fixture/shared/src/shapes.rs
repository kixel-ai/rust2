//! Shapes.

/// A point.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
	pub x: i64,
	y: i64,
}

impl Point {
	pub fn new(x: i64, y: i64) -> Self {
		Self { x, y }
	}
	fn norm1(&self) -> i64 {
		self.x.abs() + self.y.abs()
	}
}

/// A function named like the module this file imports, as rust2-ts's `ty` is.
use std::fmt;
use std::io::Write as _;

fn fmt(point: &Point) -> String {
	let mut out = Vec::new();
	write!(out, "{}", point.x).expect("writes to a Vec");
	String::from_utf8(out).expect("UTF-8") + &format!("{:?}", fmt::Alignment::Left)
}

pub trait Area {
	fn area(&self) -> i64;
}

impl Area for Point {
	fn area(&self) -> i64 {
		0
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn norm() {
		let p = Point::new(3, -4);
		assert_eq!(p.norm1(), 7);
		assert_eq!(p.y, -4);
		assert_eq!(p.area(), 0);
		assert_eq!(fmt(&p), "3Left");
	}
}
