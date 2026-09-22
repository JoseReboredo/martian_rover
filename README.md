# martian_rover

See [tests/README.md](tests/README.md) for notes on the integration tests structure.

## Code Review Findings

A structural review of the codebase, most significant first:

1. **No test proves `ForwardStrategy` writes a scent into the same `Grid` the processor uses.** `tests/domain/services/instruction_processor_test.rs` has this assertion commented out (`// Borrow issue due to the ownership of Grid injected into the Strategy.. keep like this for now.`), since the `Grid` passed into `InstructionProcessor::new` is moved and no longer reachable from the test afterward. Reading a scent is tested (via a grid pre-seeded before construction); writing one as a direct consequence of a robot going out of bounds isn't.
2. **`Instruction` and `Orientation` parse via two different idioms.** `Orientation` implements `TryFrom<char>`; `Instruction` still goes through `FromStr` with a manual `to_string()` bridge (`Instruction::from_str(&instruction.to_string())` in `robot_service.rs`), allocating a `String` per instruction just to parse one `char`. Worth standardizing on one approach — `TryFrom<char>` fits both, since the real inputs are per-character.
3. **`RobotService::move_robot` panics on malformed input.** Both `Orientation::try_from(...).unwrap()` and `Instruction::from_str(...).unwrap()` crash the process on invalid input rather than surfacing a recoverable error, since `move_robot` returns `Robot` rather than `Result<Robot, _>`. Not urgent while nothing feeds it untrusted input, but will matter once `main.rs` becomes a real entry point.
4. **`Grid.lower_left` is decorative.** `is_coordinate_on_grid` hardcodes `< 0` for the lower bound instead of reading `self.lower_left`, which is why the compiler flags the field as unread outside tests. Either use it in the bounds check or remove it.
5. **Minor dead code / stale comments**: unused imports in `orientation.rs` (`std::str::FromStr`), `robot.rs` (`Coordinate`, `Orientation`), `instruction_strategy.rs` (`Instruction`), and `main.rs` (`Position`); a stale comment in `robot_service.rs` suggesting `position_command.orientation.parse::<Orientation>()`, which wouldn't compile since `orientation` is a `char` and `parse` is a `str`/`String` method.

## Architecture Assessment

The domain model is well-architected for its size: clean layer separation (application depends on domain, never the reverse), a consistently applied entity/value-object rule (entities keep fields private behind accessors; value objects expose fields publicly since they carry no invariants), and genuine open/closed extensibility via the strategy pattern — a new instruction is a new file plus one `HashMap` entry, with no existing code touched.

**The one decision worth revisiting: where `Grid` lives.** `Grid` is a private implementation detail of `ForwardStrategy` (`grid: RefCell<Grid>`) rather than an explicit, shared piece of state flowing through the whole instruction-processing pipeline. `Grid` and `Robot` are conceptual peers — both are core domain concepts the processing flow operates on — but only `Robot` is passed explicitly everywhere; `Grid` is reachable only through interior mutability, hidden inside one strategy. Consequences:
- **Testability**: this is why nothing currently proves `add_scent` writes into the same `Grid` instance the processor holds (finding #1 above) — a symptom of the ownership model, not a one-off test gap.
- **Discoverability**: `Grid` is invisible at the level of `InstructionProcessor`/`InstructionStrategy` — it only appears once `ForwardStrategy` specifically is opened.
- **Extensibility risk**: only `Forward` needs `Grid` today, so it's contained, but `Grid` is exactly the kind of shared "world state" that tends to grow more consumers over time (e.g. multiple robots processed in sequence against one grid — the kata's actual real-world shape), and each new consumer would need its own way of reaching the same `RefCell<Grid>`, which doesn't compose cleanly.

This was weighed against passing `Grid` explicitly into every strategy (`fn process(&self, robot: &mut Robot, grid: &mut Grid)`), rejected earlier because `Left`/`RightStrategy` would carry an unused parameter. In hindsight, that small, visible cost scales better as a design than the invisible coupling `RefCell<Grid>` introduces.

**Other architectural gaps**, less significant than the `Grid` question:
- No error boundary between `application` and `domain` — no `Result`-based contract crosses that layer boundary yet (see finding #3).
- No standardized conversion idiom across value objects yet (see finding #2).
- No composition root exists yet — `main.rs` is still a stub, and `infrastructure/` is empty. Nothing wires `Grid` → `InstructionProcessor` → `RobotService` together for an actual run, and nothing reads real input or writes real output yet. Worth planning deliberately how multiple robots/lines of input get processed against one shared `Grid` across a whole program run, since that is exactly where the `Grid`-ownership question above will matter most.

## General Coding Standards

- **Naming & readability**: strong. Types and functions are named for what they do (`ForwardStrategy`, `set_as_lost`, `is_coordinate_on_grid`); test names are long and explicit (`process_instruction_forward_skip_instruction_if_position_stored_as_grid_scent`) rather than terse, so a failing test communicates what broke without opening the file.
- **SOLID adherence**: good, with one deliberate, known exception. Single Responsibility holds throughout; Open/Closed is genuinely achieved via the strategy pattern; dependency direction is correct (application → domain, never reversed). Interface Segregation is knowingly traded off in the `Grid`-ownership decision above — a reasoned trade-off, not an oversight.
- **Testing discipline**: the strongest part of the project. Coverage exists at every layer (value objects, entities, strategies via integration, full end-to-end scenarios), and integration tests document intent alongside assertions — e.g. the ASCII position traces in `robot_service_test.rs` comments (`00N->F->01N->F->02N->R->02E`).
- **Error-handling maturity**: the weakest link. `.unwrap()` at the application boundary means invalid input crashes the process rather than being represented as a value — idiomatic Rust leans on `Result` propagating outward via `?`, and that discipline currently stops at the domain layer.
- **Comment hygiene**: over-dense in places. Many comments explain Rust mechanics (why `&self` vs `&mut self`, borrow-checker reasoning) rather than domain rationale — useful while learning the language, but a production codebase would trim these down to only the non-obvious *why*, not language teaching left inline.
- **Overall**: closer to how a careful mid-to-senior engineer writes when learning a new language than a beginner just getting things to compile. Domain modeling, test discipline, and willingness to name and reason about trade-offs are the strongest signals. Error handling and comment density are the two concrete gaps between this and a codebase that reads as production-shipped.
