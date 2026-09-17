use uuid::Uuid;
use crate::domain::value_objects::{Coordinate, Position};

pub struct Grid {
    id: uuid::Uuid,
    lower_left: Coordinate,
    upper_right: Coordinate,
    scent_list: Vec<Position>,
}

// impl Default for Grid {
//     fn default() -> Self {
//         Self {
//             id: Uuid::new_v4(),
//             lower_left: Coordinate{x: 0, y: 0},
//             upper_right: Coordinate{x: 50, y: 50},
//             scent_list: Vec::new(),
//         }
//     }
// }

impl Grid {
    pub fn new(upper_right: Coordinate) -> Self {
        Self {
            id: Uuid::new_v4(),
            lower_left: Coordinate{ x: 0, y: 0 },
            scent_list: Vec::new(),
            upper_right,
        }
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;

    #[test]
    fn instantiate_new_grid_works_properly() {
        let grid = Grid::new(Coordinate{x: 10, y: 10});

        assert!(!grid.id.is_nil());// check the value is set by default
        assert_eq!(grid.lower_left.x, 0); // default value
        assert_eq!(grid.lower_left.y, 0); // default value
        assert_eq!(grid.upper_right.x, 10);
        assert_eq!(grid.upper_right.y, 10);
        assert_eq!(grid.scent_list.len(), 0); // checking the list is empty by default
    }
}