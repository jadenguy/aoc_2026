#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Coord(pub i64, pub i64);

impl Coord {
    pub fn subtract(self, other: Self) -> Self {
        Coord(self.0 - other.0, self.1 - other.1)
    }
    pub fn divide(self, denominator: i64) -> Self {
        Coord(self.0 / denominator, self.1 / denominator)
    }
    pub fn multiply(self, multiplier: i64) -> Self {
        Coord(self.0 * multiplier, self.1 * multiplier)
    }
    pub fn add(self, other: Self) -> Self {
        Coord(self.0 + other.0, self.1 + other.1)
    }
}
