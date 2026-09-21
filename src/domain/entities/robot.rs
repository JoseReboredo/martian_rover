use uuid::Uuid;
use crate::domain::value_objects::{Coordinate, Orientation, Position};

pub struct Robot {
    pub id: Uuid,
    pub position: Position,
    pub lost: bool,
}

// - Method — a function inside impl that takes self (self, &self, or &mut self) as its first parameter. Called with dot syntax: robot.turn_left().
// - Associated function — a function inside impl that does not take self. Called through the type name: Orientation::new(...) style, Grid::new(...), etc. (new itself is the classic example.)
//
// Technically "method" is a subset of "associated function" in the spec's terminology, but in everyday use people say "method" specifically for the self-taking kind and "associated function" for the rest
// — same split as your rotate_left(orientation: Orientation) vs rotate_left(self) conversation earlier, just naming the two categories.

impl Robot {
    pub fn new(position: Position) -> Self {
        Self { id: Uuid::new_v4(), position, lost: false }
    }

    // - self — takes ownership, consumes the value. The caller's original binding is gone afterward (moved), unless the type is Copy.
    //   You use this when the method conceptually produces a new value from an old one — a transformation, not an in-place edit.
    //   Method chaining relies on this: robot.turn_left().turn_right() only works if turn_left returns something (Self) you can immediately call .turn_right() on.
    //
    // - &self — borrows immutably. Caller keeps ownership, method can read fields but not change them.
    //   Used for query/accessor methods — fn is_lost(&self) -> bool, anything that doesn't need to alter state.
    //
    // - &mut self — borrows mutably. Caller keeps ownership, method can change fields in place, but returns nothing (usually ()).
    //   Call sites don't reassign: robot.turn_left();, not robot = robot.turn_left(); — but the variable holding robot must itself be declared let mut robot = ....
    pub fn turn_left(&mut self) {
        self.position.orientation = self.position.orientation.rotate_left();
    }

    pub fn turn_right(&mut self) {
        self.position.orientation = self.position.orientation.rotate_right();
    }

    pub fn calculate_new_forward_position(self) -> Position {
        match self.position.orientation {
            Orientation::North => {
                Position {
                    coordinate: Coordinate { x: self.position.coordinate.x, y: self.position.coordinate.y + 1 },
                    ..self.position
                }
            },
            Orientation::West => {
                Position {
                    coordinate: Coordinate { x: self.position.coordinate.x - 1, y: self.position.coordinate.y },
                    ..self.position
                }
            },
            Orientation::South => {
                Position {
                    coordinate: Coordinate { x: self.position.coordinate.x, y: self.position.coordinate.y -1 },
                    ..self.position
                }
            },
            Orientation::East => {
                Position {
                    coordinate: Coordinate { x: self.position.coordinate.x + 1, y: self.position.coordinate.y },
                    ..self.position
                }
            }
        }
    }

    pub fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    pub fn set_as_lost(&mut self) {
        self.lost = true;
    }
}
#[cfg(test)]
mod robot_tests {
    use crate::domain::value_objects::{Coordinate, Orientation};
    use super::*;

    #[test]
    fn instantiate_new_robot_works_properly() {
        let uuid = Uuid::new_v4();
        let robot = Robot {
            id: uuid,
            position: Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East },
            lost: false,
        };

        assert_eq!(robot.id, uuid);
        assert_eq!(robot.position.coordinate.x, 0);
        assert_eq!(robot.position.coordinate.y, 3);
        assert_eq!(robot.position.orientation, Orientation::East);
    }

    fn instantiate_new_robot_using_new_method_works_properly() {
        let mut robot = Robot::new(
            Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        );

        assert!(!robot.id.is_nil());
        assert_eq!(robot.position.coordinate.x, 0);
        assert_eq!(robot.position.coordinate.y, 3);
        assert_eq!(robot.position.orientation, Orientation::East);
    }

    #[test]
    fn turn_left_works_properly() {
        let mut robot = Robot::new(
            Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        );
        robot.turn_left();

        assert_eq!(robot.position.orientation, Orientation::North);
    }

    #[test]
    fn turn_right_works_properly() {
        let mut robot = Robot::new(
            Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        );
        robot.turn_right();

        assert_eq!(robot.position.orientation, Orientation::South);
    }

    #[test]
    fn set_as_lost_works() {
        let mut robot = Robot::new(
            Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        );

        robot.set_as_lost();

        assert!(robot.lost);
    }

    macro_rules! calculate_new_forward_position_test {
        ($name:ident, $x:expr, $y:expr, $orientation:expr, $expected_x:expr, $expected_y:expr) => {
            #[test]
            fn $name() {
                let robot = Robot::new(
                    Position { coordinate: Coordinate{x: $x, y: $y}, orientation: $orientation }
                );

                let new_position = robot.calculate_new_forward_position();

                assert_eq!(new_position.coordinate.x, $expected_x);
                assert_eq!(new_position.coordinate.y, $expected_y);
            }
        };
    }

    calculate_new_forward_position_test!(calculate_new_forward_position_works_moving_forward_north, 0, 3, Orientation::North, 0, 4);
    calculate_new_forward_position_test!(calculate_new_forward_position_works_moving_forward_west, 2, 3, Orientation::West, 1, 3);
    calculate_new_forward_position_test!(calculate_new_forward_position_works_moving_forward_south, 0, 3, Orientation::South, 0, 2);
    calculate_new_forward_position_test!(calculate_new_forward_position_works_moving_forward_east, 0, 3, Orientation::East, 1, 3);
}
