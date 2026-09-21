use crate::domain::services::strategies::instruction_strategy::InstructionStrategy;
use crate::domain::entities::Robot;

pub struct LeftStrategy;

impl InstructionStrategy for LeftStrategy {
    fn process(&self, robot: &mut Robot) {
        robot.turn_left()
    }
}