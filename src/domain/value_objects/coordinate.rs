#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Coordinate {
    pub x: i64, // we are allowing all type of Coordinate, the business logic won't be set here
    pub y: i64,
}

#[cfg(test)]
mod coordinate_tests {
    use super::*;

    #[test]
    fn instantiate_coordinates_works_properly() {
        let coordinate = Coordinate { x: 0, y: 2 };

        assert_eq!(coordinate.x, 0);
        assert_eq!(coordinate.y, 2);
    }
}
