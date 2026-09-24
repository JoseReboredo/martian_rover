use std::fmt;
use crate::application::commands::instructions_command::InstructionsCommandError::TooLong;

#[derive(Debug, PartialEq)]
pub struct InstructionsCommand {
    command: String,
}

impl InstructionsCommand {
    pub fn new(command: String) -> Result<InstructionsCommand, InstructionsCommandError> {
        if command.len() > 100 {
            return Err(TooLong);
        }

        Ok(InstructionsCommand { command })
    }

    pub fn get_command(&self) -> &String {
        &self.command
    }
}

// Err and Error are two different things, easy to conflate:
//
//   - Err is one of the two variants of Result<T, E> — the enum is enum Result<T, E> { Ok(T), Err(E) }. Err(x) just means "this is the failure case, and it's wrapping x."
//     It's exactly like Some/None for Option — a plain variant constructor, not a type of its own.
//   - Error (as in std::error::Error) is a trait — a behavior contract. A type that implements it is promising it has a Display (human-readable message) and a Debug impl, plus an optional source() for chaining ("this error was caused by that other error").
//     Your E in Result<T, E> doesn't have to implement std::error::Error — it can be anything, even a plain String — but implementing it is what makes a type "a proper Rust error type" that plays nicely with ?, Box<dyn Error>, and error-reporting tools.

#[derive(Debug, PartialEq)]
pub enum InstructionsCommandError {
    // Unknown instruction
    TooLong,
}

impl fmt::Display for InstructionsCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TooLong => write!(f, "instruction string must be at most 50 characters"),
        }
    }
}

// The impl std::error::Error for InstructionsCommandError {} body can stay empty — source() defaults to None, and Debug+Display (which you now have) are the only hard requirements.
// This last impl is what formally marks it as a "real" Rust error type; skippable if you never need to convert it into Box<dyn Error>, but cheap and idiomatic to add.
impl std::error::Error for InstructionsCommandError {}


#[cfg(test)]
mod instructions_command_test {
    use crate::application::commands::instructions_command::InstructionsCommandError;
    use crate::application::commands::InstructionsCommand;

    #[test]
    fn instructions_command_new_works_correctly() {
        let res = InstructionsCommand::new(String::from("RFR"));

        assert_eq!(res.unwrap().command, "RFR");
    }

    #[test]
    fn instructions_command_new_returns_error_for_too_long() {
        let value: String = std::iter::repeat('R').take(101).collect();
        let res = InstructionsCommand::new(
            String::from(value)
        );

        assert_eq!(res.unwrap_err(), InstructionsCommandError::TooLong);
    }
}
