use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use crate::application::commands::{InstructionsCommand, PositionCommand};
use crate::application::robot_service::RobotService;
use crate::domain::entities::Grid;
use crate::domain::services::InstructionProcessor;
use crate::domain::value_objects::Coordinate;

pub fn run() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1];

    let file = File::open(file_path).expect("could not open file");
    let reader = BufReader::new(file);

    let mut lines = reader.lines();

    let first_line = lines.next().unwrap().unwrap();
    let mut first_line_parts = first_line.split_whitespace();

    // instantiating the Robot Service
    let grid = Grid::new(
        Coordinate {
            x: first_line_parts.next().unwrap().parse().unwrap(),
            y: first_line_parts.next().unwrap().parse().unwrap()
        }
    );

    let robot_service = RobotService::new(InstructionProcessor::new(grid));

    while let Some(position_line) = lines.next() {
        let position_line = position_line.unwrap(); // ownership issue, we need to bind it to let
        if position_line.trim().is_empty() { // skips blank lines
            continue;
        }

        let mut position_line_parts = position_line.split_whitespace();
        let instruction_line = lines.next().unwrap();

        let robot = robot_service.move_robot(
            PositionCommand {
                x: position_line_parts.next().unwrap().parse().unwrap(),
                y: position_line_parts.next().unwrap().parse().unwrap(),
                orientation: position_line_parts.next().unwrap().parse().unwrap()
            },
            InstructionsCommand {
                command: instruction_line.unwrap()
            },
        );

        // display result

        let position = robot.get_position();
        let lost_suffix = if robot.is_lost() { " LOST" } else { "" };

        println!(
            "{} {} {}{}",
            position.coordinate.x,
            position.coordinate.y,
            char::from(position.orientation),
            lost_suffix
        );
    }
}
