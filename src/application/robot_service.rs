use crate::application::commands::{InstructionsCommand, PositionCommand};
use crate::domain::entities::Robot;
use crate::domain::services::InstructionProcessor;
use crate::domain::value_objects::{Coordinate, Instruction, Orientation, Position};
use std::str::FromStr;

pub struct RobotService {
    processor: InstructionProcessor,
}

impl RobotService {
    pub fn new(processor: InstructionProcessor) -> Self {
        RobotService { processor }
    }

    pub fn move_robot(
        &self,
        position_command: PositionCommand,
        instructions: InstructionsCommand,
    ) -> Robot {
        // could to also
        // this would use the FromStr by default
        // position_command.orientation.parse::<Orientation>();

        let mut robot = Robot::new(Position {
            coordinate: Coordinate {
                x: position_command.get_x(),
                y: position_command.get_y(),
            },
            orientation: Orientation::try_from(position_command.get_orientation()).unwrap(),
        });

        // to be able to iterate over a str by characters use chars()
        for instruction in instructions.get_command().chars() {
            self.processor.process(
                Instruction::from_str(&instruction.to_string()).unwrap(),
                &mut robot,
            );
            if robot.is_lost() {
                break;
            }
        }

        robot
    }
}
