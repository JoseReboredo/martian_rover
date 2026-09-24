use crate::domain::entities::{Grid, Robot};
use crate::domain::services::strategies::InstructionStrategy;
use std::cell::RefCell;

//The error is something like "cannot borrow self.grid as mutable, as it is behind a & reference" (E0596), and here's why:
//
//   InstructionStrategy::process is fn process(&self, robot: &mut Robot) — self is a shared reference to ForwardStrategy. Rust's aliasing rule says: through a shared reference,
//   everything you reach is also only reachable as shared. It doesn't matter that grid itself is a plain field, not marked immutable in any special way — the moment you're holding
//   &ForwardStrategy rather than &mut ForwardStrategy, self.grid can only ever give you &Grid, never &mut Grid. But add_scent(&mut self, position: Position) requires &mut Grid to call
//   — hence the conflict.
//
//   process can't just become &mut self either — it's a trait method shared across LeftStrategy/RightStrategy/ForwardStrategy, dispatched through Box<dyn InstructionStrategy> inside a
//   HashMap, itself called from InstructionProcessor::process(&self, ...). Changing the signature would cascade &mut self all the way up through InstructionProcessor too, and disturb
//   strategies that don't even need it.

// This is exactly the interior-mutability case I mentioned earlier: wrap the field as RefCell<Grid> instead of Grid:
//
//   pub struct ForwardStrategy {
//       grid: RefCell<Grid>,
//   }
//
//   RefCell lets you get a mutable borrow out of a shared reference — but the borrow-checking that normally happens at compile time gets deferred to runtime instead. Concretely:
//
//   - Read-only access: self.grid.borrow().is_coordinate_on_grid(&new_position.coordinate) — borrow() gives you a Ref<Grid> (shared).
//   - Mutating access: self.grid.borrow_mut().add_scent(...) — borrow_mut() gives you a RefMut<Grid> (exclusive), which lets you call &mut self methods on the Grid inside.
//
//   Both calls still go through self as &self — RefCell is the thing doing the actual mutable-access trick internally, ForwardStrategy::process itself stays &self, satisfying the
//   trait. The cost: if you ever hold a Ref and try to get a RefMut at the same time (or vice versa), it panics at runtime with already borrowed: BorrowMutError instead of catching it
//   at compile time — worth knowing about, but not something you'll hit here since your read (is_coordinate_on_grid) and write (add_scent) happen in separate, non-overlapping calls,
//   not simultaneously.
//
//   RefCell<T> is only for use in single-threaded scenarios and will give you a compile-time error if you try using it in a multithreaded context.
//
// @see https://doc.rust-lang.org/book/ch15-05-interior-mutability.html
pub struct ForwardStrategy {
    grid: RefCell<Grid>,
}

impl ForwardStrategy {
    pub fn new(grid: Grid) -> Self {
        Self {
            grid: RefCell::new(grid),
        }
    }
}

impl InstructionStrategy for ForwardStrategy {
    fn process(&self, robot: &mut Robot) {
        let new_position = robot.get_position().next();
        if self.grid.borrow().is_scent(&robot.get_position()) {
            return;
        }

        if self
            .grid
            .borrow()
            .is_coordinate_on_grid(&new_position.coordinate)
        {
            robot.set_position(new_position);
        } else {
            robot.set_as_lost();

            // The cloning idea itself is correct, for a specific reason worth naming: robot.position lives behind &mut Robot
            // — you don't own robot, you're just borrowing it
            // — so you can't move position out of it into scent_list (that would leave robot partially moved, which Rust won't allow through a borrow).
            // You need an independent, owned Position to push into the Vec, while robot keeps its own intact (a lost robot still needs a valid, usable position
            // — it's just frozen at its last spot). Cloning (duplicating the value rather than moving it) is exactly the right tool for that.
            self.grid
                .borrow_mut()
                .add_scent(robot.get_position().clone());
        }
    }
}
