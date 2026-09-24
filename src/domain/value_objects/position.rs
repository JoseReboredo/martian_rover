use crate::domain::value_objects::{Coordinate, Orientation};
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Position {
    pub coordinate: Coordinate,
    pub orientation: Orientation,
}

impl Position {
    pub fn next(&self) -> Position {
        match self.orientation {
            Orientation::North => Position {
                coordinate: Coordinate {
                    x: self.coordinate.x,
                    y: self.coordinate.y + 1,
                },
                orientation: self.orientation,
            },
            Orientation::West => Position {
                coordinate: Coordinate {
                    x: self.coordinate.x - 1,
                    y: self.coordinate.y,
                },
                orientation: self.orientation,
            },
            Orientation::South => Position {
                coordinate: Coordinate {
                    x: self.coordinate.x,
                    y: self.coordinate.y - 1,
                },
                orientation: self.orientation,
            },
            Orientation::East => Position {
                coordinate: Coordinate {
                    x: self.coordinate.x + 1,
                    y: self.coordinate.y,
                },
                orientation: self.orientation,
            },
        }
    }
}

#[cfg(test)]
mod position_tests {
    use super::*;

    #[test]
    fn instantiate_position_works_properly() {
        let position = Position {
            coordinate: Coordinate { x: 1, y: 2 },
            orientation: Orientation::North,
        };

        assert_eq!(position.coordinate.x, 1);
        assert_eq!(position.coordinate.y, 2);
        assert_eq!(position.orientation, Orientation::North);
    }

    macro_rules! next_position_test {
        ($name:ident, $x:expr, $y:expr, $orientation:expr, $expected_x:expr, $expected_y:expr) => {
            #[test]
            fn $name() {
                let position = Position {
                    coordinate: Coordinate { x: $x, y: $y },
                    orientation: $orientation,
                };

                let new_position = position.next();

                assert_eq!(new_position.coordinate.x, $expected_x);
                assert_eq!(new_position.coordinate.y, $expected_y);
            }
        };
    }

    next_position_test!(
        next_position_works_moving_forward_north,
        0,
        3,
        Orientation::North,
        0,
        4
    );
    next_position_test!(
        next_position_works_moving_forward_west,
        2,
        3,
        Orientation::West,
        1,
        3
    );
    next_position_test!(
        next_position_works_moving_forward_south,
        0,
        3,
        Orientation::South,
        0,
        2
    );
    next_position_test!(
        next_position_works_moving_forward_east,
        0,
        3,
        Orientation::East,
        1,
        3
    );
}
