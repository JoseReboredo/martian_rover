use crate::domain::entities::Robot;
use crate::domain::services::strategies::{InstructionStrategy};

pub struct RightStrategy;

impl InstructionStrategy for RightStrategy {
    fn process(&self, robot: &mut Robot) {
        robot.turn_right();
    }
}