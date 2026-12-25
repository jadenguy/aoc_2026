#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Coord(pub i64, pub i64);

impl Coord {
    // pub fn sub(self, other: Self) -> Self {
    //     Coord(self.0 - other.0, self.1 - other.1)
    // }
    // pub fn divide(self, other: i64) -> Self {
    //     Coord(self.0 / other, self.1 / other)
    // }
    // pub fn multiply(self, other: i64) -> Self {
    //     Coord(self.0 * other, self.1 * other)
    // }
    // pub fn add(self, other: Self) -> Self {
    //     Coord(self.0 + other.0, self.1 + other.1)
    // }
}
