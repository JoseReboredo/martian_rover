use crate::domain::services::strategies::instruction_strategy::InstructionStrategy;
use crate::domain::value_objects::Instruction;
use crate::domain::entities::Robot;

pub struct LeftStrategy;

impl InstructionStrategy for LeftStrategy {
    fn process(&self, instruction: Instruction, robot: Robot) {
        
    }
}