use crate::domain::entities::Robot;
use crate::domain::services::strategies::{InstructionStrategy};
use crate::domain::value_objects::Instruction;

pub struct ForwardStrategy;

impl InstructionStrategy for ForwardStrategy {
    fn process(&self, instruction: Instruction, robot: Robot) {

    }
}