use uuid::Uuid;
use crate::domain::value_objects::Position;

pub struct Robot {
    id: Uuid,
    position: Position,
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
}