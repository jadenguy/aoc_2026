#[cfg(test)]
mod tests {
    use super::coords::Coord;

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
