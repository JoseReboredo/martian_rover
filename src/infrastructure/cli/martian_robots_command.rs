use crate::application::commands::{InstructionsCommand, PositionCommand};
use crate::application::robot_service::RobotService;
use crate::domain::entities::Grid;
use crate::domain::services::InstructionProcessor;
use crate::domain::value_objects::Coordinate;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    let file_path = args.get(1).ok_or("usage: martian_rover_rust <input-file>")?;
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut lines = reader.lines();

    let first_line = lines.next().ok_or("empty file")??;
    let mut first_line_parts = first_line.split_whitespace();

    // instantiating the Robot Service
    let grid = Grid::new(Coordinate {
        x: first_line_parts.next().ok_or("file with wrong format")?.parse()?,
        y: first_line_parts.next().ok_or("file with wrong format")?.parse()?,
    });

    let robot_service = RobotService::new(InstructionProcessor::new(grid));

    while let Some(position_line) = lines.next() {
        let position_line = position_line?; // ownership issue, we need to bind it to let
        if position_line.trim().is_empty() {
            // skips blank lines
            continue;
        }

        let mut position_line_parts = position_line.split_whitespace();
        let instruction_line = lines.next().unwrap();

        let robot = robot_service.move_robot(
            PositionCommand::new(
                position_line_parts.next().ok_or("file with wrong format")?.parse()?,
                position_line_parts.next().ok_or("file with wrong format")?.parse()?,
                position_line_parts.next().ok_or("file with wrong format")?.parse()?,
            )?,
            InstructionsCommand::new(instruction_line?)?,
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

    Ok(())
}
