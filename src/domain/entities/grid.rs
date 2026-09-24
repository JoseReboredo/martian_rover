use crate::domain::value_objects::{Coordinate, Position};
use uuid::Uuid;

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
            lower_left: Coordinate { x: 0, y: 0 },
            scent_list: Vec::new(),
            upper_right,
        }
    }

    // Problem condition say the grid will always be between (0,0) and (50, 50)
    pub fn is_coordinate_on_grid(&self, coordinate: &Coordinate) -> bool {
        if coordinate.x < 0 || coordinate.y < 0 {
            // negative values are not allowed with Coordinate this case can not really happen
            return false;
        }

        if coordinate.x > self.upper_right.x || coordinate.y > self.upper_right.y {
            return false;
        }

        true
    }

    pub fn add_scent(&mut self, position: Position) {
        self.scent_list.push(position);
    }

    // The .contains() method in Rust compares by value, not by pointer.
    // When you call slice.contains(&value) or vec.contains(&value), Rust implicitly uses the == operator (PartialEq).
    // In Rust, comparing references or passing them into methods like .contains() automatically dereferences them to compare the underlying data ("deep equality" or "semantic equality")
    pub fn is_scent(&self, position: &Position) -> bool {
        self.scent_list.contains(&position)
    }
}

#[cfg(test)]
mod grid_tests {
    use super::*;
    use crate::domain::value_objects::Orientation;

    #[test]
    fn instantiate_new_grid_works_properly() {
        let grid = Grid::new(Coordinate { x: 10, y: 10 });

        assert!(!grid.id.is_nil()); // check the value is set by default
        assert_eq!(grid.lower_left.x, 0); // default value
        assert_eq!(grid.lower_left.y, 0); // default value
        assert_eq!(grid.upper_right.x, 10);
        assert_eq!(grid.upper_right.y, 10);
        assert_eq!(grid.scent_list.len(), 0); // checking the list is empty by default
    }

    #[test]
    fn is_coordinate_on_grid_return_true() {
        let grid = Grid::new(Coordinate { x: 10, y: 10 });

        assert!(grid.is_coordinate_on_grid(&Coordinate { x: 2, y: 3 }));
    }

    #[test]
    fn is_coordinate_on_grid_return_false() {
        let grid = Grid::new(Coordinate { x: 10, y: 10 });

        assert!(!grid.is_coordinate_on_grid(&Coordinate { x: 20, y: 3 }));
    }

    #[test]
    fn add_scent_works_properly() {
        let mut grid = Grid::new(Coordinate { x: 10, y: 10 });

        // empty list before adding a scent
        assert_eq!(grid.scent_list.len(), 0);

        grid.add_scent(Position {
            coordinate: Coordinate { x: 2, y: 10 },
            orientation: Orientation::North,
        });

        assert_eq!(grid.scent_list.len(), 1);
    }

    #[test]
    fn is_scent_returns_true() {
        let mut grid = Grid::new(Coordinate { x: 10, y: 10 });
        let pos = Position {
            coordinate: Coordinate { x: 2, y: 10 },
            orientation: Orientation::North,
        };
        grid.add_scent(pos);

        assert!(grid.is_scent(&pos))
    }

    #[test]
    fn is_scent_returns_false() {
        let grid = Grid::new(Coordinate { x: 10, y: 10 });
        let pos = Position {
            coordinate: Coordinate { x: 2, y: 10 },
            orientation: Orientation::North,
        };

        assert!(!grid.is_scent(&pos))
    }
}
