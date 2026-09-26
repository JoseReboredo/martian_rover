use std::fmt;

#[derive(Debug, PartialEq)]
pub struct PositionCommand {
    x: i64,
    y: i64,
    orientation: char, // to be stored in the stack, we know the size
}

impl PositionCommand {
    pub fn new(x: i64, y: i64, orientation: char) -> Result<PositionCommand, PositionCommandError> {
        if x < 0 || y < 0 || x > 50 || y > 50 {
            return Err(PositionCommandError::InvalidCoordinate)
        }
        if !"NWSE".contains(orientation) {
            return Err(PositionCommandError::InvalidOrientation)
        }

        Ok(PositionCommand { x, y, orientation, })
    }

    pub fn get_x(&self) -> i64 {
        self.x
    }

    pub fn get_y(&self) -> i64 {
        self.y
    }

    pub fn get_orientation(&self) -> char {
        self.orientation
    }
}

#[derive(Debug, PartialEq)]
pub enum PositionCommandError {
    InvalidCoordinate,
    InvalidOrientation,
}

impl fmt::Display for PositionCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PositionCommandError::InvalidCoordinate => write!(f, "Instruction string must be at most 50 characters"),
            PositionCommandError::InvalidOrientation => write!(f, "Non valid orientation"),
        }
    }
}

impl std::error::Error for PositionCommandError {}

#[cfg(test)]
mod position_command_test {
    use super::*;

    #[test]
    fn test_new_returns_correct_instance() {
        let res = PositionCommand::new(10, 10, 'N');

        assert!(res.is_ok());
    }

    #[test]
    fn test_new_returns_an_error_invalid_coordinate() {
        let res = PositionCommand::new(10, 52, 'N');

        assert_eq!(res.unwrap_err(), PositionCommandError::InvalidCoordinate);
    }

    #[test]
    fn test_new_returns_an_error_invalid_orientation() {
        let res = PositionCommand::new(10, 10, 'T');

        assert_eq!(res.unwrap_err(), PositionCommandError::InvalidOrientation);
    }
}
