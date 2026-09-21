use std::collections::HashMap;
use crate::domain::entities::Grid;
use crate::domain::entities::Robot;
use crate::domain::services::strategies::{InstructionStrategy, LeftStrategy, RightStrategy, ForwardStrategy};
use crate::domain::value_objects::Instruction;

pub struct InstructionProcessor {
    strategies: HashMap<Instruction, Box<dyn InstructionStrategy>>,
}

impl InstructionProcessor {
    pub fn new(grid: Grid) -> Self {
        // If HashMap::new() has no type annotation, the compiler infers the value type from your first insert call — Box::new(LeftStrategy) and "locks it in",
        // which is concretely Box<LeftStrategy>, not yet Box<dyn InstructionStrategy>. That inference sticks, so the second insert (a Box<RightStrategy>) doesn't match, and neither does the field it eventually gets assigned to.
        let mut strategies : HashMap<Instruction, Box<dyn InstructionStrategy>>= HashMap::new();
        strategies.insert(Instruction::L,  Box::new(LeftStrategy));
        strategies.insert(Instruction::R,  Box::new(RightStrategy));
        strategies.insert(Instruction::F,  Box::new(ForwardStrategy::new(grid)));

        Self {
            strategies
        }
    }

    // - Method, not associated function: it needs self.strategies to look up the right strategy (self.strategies.get(&instruction)).
    // An associated function (no self param) has no access to instance data at all — it'd have no way to reach strategies.
    //
    // - &self, not self: taking self by value would consume the InstructionProcessor — move it, and it'd be gone after the first process() call.
    // Since you'll presumably call process() once per instruction in a loop over the whole instruction string, the processor needs to survive across calls, so borrowing (&self) is required.
    //
    // - &self, not &mut self: correct, because the body only reads self.strategies (.get(...)) — it never inserts, removes, or reassigns anything in the HashMap.
    // No mutation of the struct's own state occurs, so an immutable borrow is sufficient. &mut self is reserved for methods that actually need to change the struct after construction.

    //  InstructionStrategy::process(&self, robot: &mut Robot) — robot is a mutable borrow, not an owned value and not a shared (&Robot) borrow.
    //
    //  - Not by value (robot: Robot): taking ownership would consume the robot on every single instruction. Since a strategy runs inside a loop over the whole instruction string, each strategy would have to hand a new Robot back (fn process(&self, robot: Robot) -> Robot), and the caller would have to keep rebinding it
    //    (robot = strategy.process(robot)). That works, but it's more ceremony than needed just to flip a heading or bump a coordinate.
    //  - Not &Robot (shared/immutable borrow): a shared borrow only lets you read the robot — you couldn't change its position or orientation through it. Turning/moving requires writing to the struct's fields, so a read-only borrow isn't enough.
    //  - &mut Robot: gives the strategy temporary, exclusive write access to the caller's existing Robot — it can mutate position/orientation in place — and then that access ends when process() returns; ownership never left the caller, so no move, no rebinding, no return value needed. The "exclusive" part is the
    //    compiler-enforced guarantee behind &mut: while this borrow is active, nothing else can read or write that Robot, which is exactly what's needed to safely mutate shared state.
    pub fn process(&self, instruction: Instruction, robot: &mut Robot) {
        // as_ref() not really needed here after unwrap()
        self.strategies.get(&instruction).unwrap().process(robot);
    }
}
