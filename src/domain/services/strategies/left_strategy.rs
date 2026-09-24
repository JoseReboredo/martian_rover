use crate::domain::entities::Robot;
use crate::domain::services::strategies::instruction_strategy::InstructionStrategy;

pub struct LeftStrategy;

impl InstructionStrategy for LeftStrategy {
    fn process(&self, robot: &mut Robot) {
        robot.turn_left()
    }
}
