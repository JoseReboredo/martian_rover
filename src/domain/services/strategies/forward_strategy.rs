use crate::domain::entities::{Grid, Robot};
use crate::domain::services::strategies::{InstructionStrategy};

pub struct ForwardStrategy {
    grid: Grid
}

impl ForwardStrategy {
    pub fn new(grid: Grid) -> Self {
        Self { grid }
    }
}

impl InstructionStrategy for ForwardStrategy {
    fn process(&self, robot: &mut Robot) {
        let new_position = robot.position.next();
        if self.grid.is_coordinate_on_grid(&new_position.coordinate) {
            robot.set_position(new_position);
        } else {
            robot.set_as_lost();
        }
    }
}