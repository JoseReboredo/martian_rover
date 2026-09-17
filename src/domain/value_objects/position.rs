use crate::domain::value_objects::{Coordinate, Orientation};
#[derive(Debug, PartialEq)]
pub struct Position {
    pub coordinate: Coordinate,
    pub orientation: Orientation,
}


#[cfg(test)]
mod position_tests {
    use super::*;

    #[test]
    fn instantiate_position_works_properly() {
        let position = Position {
            coordinate: Coordinate{x: 1, y: 2},
            orientation: Orientation::North,
        };

        assert_eq!(position.coordinate.x, 1);
        assert_eq!(position.coordinate.y, 2);
        assert_eq!(position.orientation, Orientation::North);
    }
}