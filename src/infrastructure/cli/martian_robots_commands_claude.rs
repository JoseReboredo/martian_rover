use crate::application::commands::instructions_command::InstructionsCommandError;
use crate::application::commands::position_command::PositionCommandError;
use crate::application::commands::{InstructionsCommand, PositionCommand};
use crate::application::robot_service::RobotService;
use crate::domain::entities::Grid;
use crate::domain::services::InstructionProcessor;
use crate::domain::value_objects::Coordinate;
use std::env;
use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Lines};
use std::str::SplitWhitespace;

#[derive(Debug)]
pub enum CliError {
    MissingArgument,
    Io(std::io::Error),
    InvalidNumber(std::num::ParseIntError),
    MalformedInput(String),
    InvalidPosition(PositionCommandError),
    InvalidInstructions(InstructionsCommandError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::MissingArgument => write!(f, "usage: martian_rover_rust <input-file>"),
            CliError::Io(e) => write!(f, "could not read input file: {e}"),
            CliError::InvalidNumber(e) => write!(f, "expected a number: {e}"),
            CliError::MalformedInput(context) => write!(f, "malformed input: {context}"),
            CliError::InvalidPosition(e) => write!(f, "invalid position: {e:?}"),
            CliError::InvalidInstructions(e) => write!(f, "invalid instructions: {e:?}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<std::io::Error> for CliError {
    fn from(e: std::io::Error) -> Self {
        CliError::Io(e)
    }
}

impl From<PositionCommandError> for CliError {
    fn from(e: PositionCommandError) -> Self {
        CliError::InvalidPosition(e)
    }
}

impl From<InstructionsCommandError> for CliError {
    fn from(e: InstructionsCommandError) -> Self {
        CliError::InvalidInstructions(e)
    }
}

pub fn run() -> Result<(), CliError> {
    let args: Vec<String> = env::args().collect();
    let file_path = args.get(1).ok_or(CliError::MissingArgument)?;

    let file = File::open(file_path)?;
    let mut lines = BufReader::new(file).lines();

    let first_line = next_non_blank_line(&mut lines)?.ok_or_else(|| {
        CliError::MalformedInput("expected a grid size line, found an empty file".into())
    })?;
    let mut first_line_parts = first_line.split_whitespace();

    let grid = Grid::new(Coordinate {
        x: next_number(&mut first_line_parts, "grid width")?,
        y: next_number(&mut first_line_parts, "grid height")?,
    });

    let robot_service = RobotService::new(InstructionProcessor::new(grid));

    while let Some(position_line) = next_non_blank_line(&mut lines)? {
        let mut position_line_parts = position_line.split_whitespace();

        let position = PositionCommand::new(
            next_number(&mut position_line_parts, "robot x")?,
            next_number(&mut position_line_parts, "robot y")?,
            next_char(&mut position_line_parts, "robot orientation")?,
        )?;

        let instruction_line = next_non_blank_line(&mut lines)?.ok_or_else(|| {
            CliError::MalformedInput(
                "expected an instruction line after a position line, found end of file".into(),
            )
        })?;
        let instructions = InstructionsCommand::new(instruction_line)?;

        let robot = robot_service.move_robot(position, instructions);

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

// Skips blank lines instead of just the current one, since a malformed file
// could have several in a row; `?` on `line` turns a read failure (e.g. invalid
// UTF-8) into a CliError instead of panicking.
fn next_non_blank_line(lines: &mut Lines<BufReader<File>>) -> Result<Option<String>, CliError> {
    for line in lines {
        let line = line?;
        if !line.trim().is_empty() {
            return Ok(Some(line));
        }
    }
    Ok(None)
}

fn next_number(parts: &mut SplitWhitespace, context: &str) -> Result<i64, CliError> {
    parts
        .next()
        .ok_or_else(|| CliError::MalformedInput(format!("missing {context}")))?
        .parse()
        .map_err(CliError::InvalidNumber)
}

fn next_char(parts: &mut SplitWhitespace, context: &str) -> Result<char, CliError> {
    parts
        .next()
        .and_then(|token| token.chars().next())
        .ok_or_else(|| CliError::MalformedInput(format!("missing {context}")))
}
