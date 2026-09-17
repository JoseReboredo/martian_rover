#[derive(Debug, PartialEq)]
pub struct Coordinate {
    pub x: u64,
    pub y: u64,
}

#[cfg(test)]
mod coordinate_tests {
    use super::*;

    #[test]
    fn instantiate_coordinates_works_properly() {
        let coordinate = Coordinate{x: 0, y:2};

        assert_eq!(coordinate.x, 0);
        assert_eq!(coordinate.y, 2);
    }
}