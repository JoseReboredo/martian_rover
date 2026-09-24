use crate::domain::value_objects::{Coordinate, Orientation, Position};
use uuid::Uuid;

pub struct Robot {
    id: Uuid,
    position: Position,
    lost: bool,
}

// - Method — a function inside impl that takes self (self, &self, or &mut self) as its first parameter. Called with dot syntax: robot.turn_left().
// - Associated function — a function inside impl that does not take self. Called through the type name: Orientation::new(...) style, Grid::new(...), etc. (new itself is the classic example.)
//
// Technically "method" is a subset of "associated function" in the spec's terminology, but in everyday use people say "method" specifically for the self-taking kind and "associated function" for the rest
// — same split as your rotate_left(orientation: Orientation) vs rotate_left(self) conversation earlier, just naming the two categories.

impl Robot {
    pub fn new(position: Position) -> Self {
        Self {
            id: Uuid::new_v4(),
            position,
            lost: false,
        }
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

    pub fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    pub fn get_position(&self) -> &Position {
        &self.position
    }

    pub fn set_as_lost(&mut self) {
        self.lost = true;
    }

    pub fn is_lost(&self) -> bool {
        self.lost
    }
}
#[cfg(test)]
mod robot_tests {
    use super::*;
    use crate::domain::value_objects::{Coordinate, Orientation};

    #[test]
    fn instantiate_new_robot_works_properly() {
        let uuid = Uuid::new_v4();
        let robot = Robot {
            id: uuid,
            position: Position {
                coordinate: Coordinate { x: 0, y: 3 },
                orientation: Orientation::East,
            },
            lost: false,
        };

        assert_eq!(robot.id, uuid);
        assert_eq!(robot.position.coordinate.x, 0);
        assert_eq!(robot.position.coordinate.y, 3);
        assert_eq!(robot.position.orientation, Orientation::East);
    }

    fn instantiate_new_robot_using_new_method_works_properly() {
        let mut robot = Robot::new(Position {
            coordinate: Coordinate { x: 0, y: 3 },
            orientation: Orientation::East,
        });

        assert!(!robot.id.is_nil());
        assert_eq!(robot.position.coordinate.x, 0);
        assert_eq!(robot.position.coordinate.y, 3);
        assert_eq!(robot.position.orientation, Orientation::East);
    }

    #[test]
    fn turn_left_works_properly() {
        let mut robot = Robot::new(Position {
            coordinate: Coordinate { x: 0, y: 3 },
            orientation: Orientation::East,
        });
        robot.turn_left();

        assert_eq!(robot.position.orientation, Orientation::North);
    }

    #[test]
    fn turn_right_works_properly() {
        let mut robot = Robot::new(Position {
            coordinate: Coordinate { x: 0, y: 3 },
            orientation: Orientation::East,
        });
        robot.turn_right();

        assert_eq!(robot.position.orientation, Orientation::South);
    }

    #[test]
    fn set_as_lost_works() {
        let mut robot = Robot::new(Position {
            coordinate: Coordinate { x: 0, y: 3 },
            orientation: Orientation::East,
        });

        robot.set_as_lost();

        assert!(robot.lost);
    }

    #[test]
    fn is_position_lost_returns_false_if_new_used() {
        let robot = Robot::new(Position {
            coordinate: Coordinate { x: 0, y: 3 },
            orientation: Orientation::East,
        });

        assert!(!robot.lost);
    }
}
