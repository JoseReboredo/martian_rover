use uuid::Uuid;
use crate::domain::value_objects::Position;

pub struct Robot {
    id: Uuid,
    position: Position,
}

impl Robot {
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

    // pub fn move_forward(self) -> Self {}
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
        };

        assert_eq!(robot.id, uuid);
        assert_eq!(robot.position.coordinate.x, 0);
        assert_eq!(robot.position.coordinate.y, 3);
        assert_eq!(robot.position.orientation, Orientation::East);
    }

    #[test]
    fn turn_left_works_properly() {
        let uuid = Uuid::new_v4();
        let mut robot = Robot {
            id: uuid,
            position: Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        };
        robot.turn_left();

        assert_eq!(robot.position.orientation, Orientation::North);
    }

    #[test]
    fn turn_right_works_properly() {
        let uuid = Uuid::new_v4();
        let mut robot = Robot {
            id: uuid,
            position: Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
        };
        robot.turn_right();

        assert_eq!(robot.position.orientation, Orientation::South);
    }
}