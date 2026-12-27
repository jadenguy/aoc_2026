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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(Coord(1, 2).add(Coord(3, 4)), Coord(4, 6));
        assert_eq!(Coord(-1, -2).add(Coord(1, 2)), Coord(0, 0));
    }

    #[test]
    fn test_subtract() {
        assert_eq!(Coord(5, 5).subtract(Coord(2, 3)), Coord(3, 2));
        assert_eq!(Coord(-3, -3).subtract(Coord(1, 1)), Coord(-4, -4));
    }

    #[test]
    fn test_multiply() {
        assert_eq!(Coord(2, 3).multiply(4), Coord(8, 12));
        assert_eq!(Coord(-2, 3).multiply(-2), Coord(4, -6));
    }

    #[test]
    fn test_divide_integer_rounding() {
        // Positive values: floor division
        assert_eq!(Coord(5, 7).divide(2), Coord(2, 3));
        // Negative values: truncation toward zero
        assert_eq!(Coord(-5, -7).divide(2), Coord(-2, -3));
        assert_eq!(Coord(-5, 7).divide(2), Coord(-2, 3));
        assert_eq!(Coord(5, -7).divide(2), Coord(2, -3));
    }
}
