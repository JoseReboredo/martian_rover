use crate::domain::entities::Robot;

/// Defines an injectable strategy for processing instructions.
pub trait InstructionStrategy {
    fn process(&self, robot: &mut Robot);
}
