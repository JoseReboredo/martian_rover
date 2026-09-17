use crate::domain::entities::Robot;
use crate::domain::value_objects::Instruction;

/// Defines an injectable strategy for processing instructions.
pub trait InstructionStrategy {
    fn process(&self, instruction: Instruction, robot: Robot);
}