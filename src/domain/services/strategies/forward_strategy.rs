use crate::domain::entities::Robot;
use crate::domain::services::strategies::{InstructionStrategy};

pub struct ForwardStrategy;

impl InstructionStrategy for ForwardStrategy {
    fn process(&self, robot: &mut Robot) {

    }
}