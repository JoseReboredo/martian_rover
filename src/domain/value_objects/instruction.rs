use std::str::FromStr;

// PartialEq and Eq are two different traits
// — PartialEq is "can compare,"
// Eq is the stronger guarantee "equality is total/reflexive," which HashMap needs on top of PartialEq.
// For a plain enum like this with no floating-point fields, deriving both together is always safe and normal.

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Instruction {
    L,
    R,
    F,
}

#[derive(Debug, PartialEq)]
pub enum InstructionError {
    // Unknown instruction
    UnKnown,
}

impl FromStr for Instruction {
    type Err = InstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "L" => Ok(Instruction::L),
            "R" => Ok(Instruction::R),
            "F" => Ok(Instruction::F),
            _ => Err(InstructionError::UnKnown),
        }
    }
}

#[cfg(test)]
mod instruction_tests {
    use super::*;

    macro_rules! from_str_test {
        ($name:ident, $input:expr, $expected:expr) => {
            #[test]
            fn $name() {
                assert_eq!(Instruction::from_str($input).unwrap(), $expected);
            }
        };
    }

    from_str_test!(from_str_maps_left, "L", Instruction::L);
    from_str_test!(from_str_maps_right, "R", Instruction::R);
    from_str_test!(from_str_maps_forward, "F", Instruction::F);

    #[test]
    fn from_str_return_error_on_unknown_instruction() {
        assert_eq!(
            Instruction::from_str("B").unwrap_err(),
            InstructionError::UnKnown
        );
    }
}
