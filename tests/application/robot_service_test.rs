use martian_rover_rust::application::commands::{InstructionsCommand, PositionCommand};
use martian_rover_rust::application::robot_service::RobotService;
use martian_rover_rust::domain::entities::Grid;
use martian_rover_rust::domain::services::InstructionProcessor;
use martian_rover_rust::domain::value_objects::{Coordinate, Orientation, Position};

// initial robot position: "00N"
// robot instructions: "FFR"
// final robot position: "02E"
// is robot lost: False
//
// Explained:
// 00N->F->01N->F->02N->R->02E
#[test]
fn move_robot_works_properly_without_loosing_the_robot() {
    let service = RobotService::new(InstructionProcessor::new(Grid::new(Coordinate {
        x: 50,
        y: 50,
    })));

    let position_command = PositionCommand {
        x: 0,
        y: 0,
        orientation: 'N',
    };
    let instructions_command = InstructionsCommand {
        command: "FFR".to_string(),
    };

    let robot = service.move_robot(position_command, instructions_command);

    assert_eq!(robot.get_position().coordinate.x, 0);
    assert_eq!(robot.get_position().coordinate.y, 2);
    assert_eq!(robot.get_position().orientation, Orientation::East);
    assert!(!robot.is_lost())
}

// initial robot position: "12S"
// robot instructions: "RLFFF"
// final robot position: "10S"
// is robot lost: True
//
// Explained:
// 12S->R->12W->L->12S->F->11S->F->10S(->F->1-1S LOST)
#[test]
fn move_robot_works_properly_ending_in_a_lost_robot() {
    let service = RobotService::new(InstructionProcessor::new(Grid::new(Coordinate {
        x: 50,
        y: 50,
    })));

    let position_command = PositionCommand {
        x: 1,
        y: 2,
        orientation: 'S',
    };
    let instructions_command = InstructionsCommand {
        command: "RLFFF".to_string(),
    };

    let robot = service.move_robot(position_command, instructions_command);

    assert_eq!(robot.get_position().coordinate.x, 1);
    assert_eq!(robot.get_position().coordinate.y, 0);
    assert_eq!(robot.get_position().orientation, Orientation::South);
    assert!(robot.is_lost())
}

// initial robot position: "03W"
// robot instructions: "LLFFFLFLFL"
// final robot position: "23S"
// is robot lost: False
//
// Explained:
// 03W->L->03S->L->03E->F->13E->F->23E->F->33E->L->33N(->F->34N SKIPPED - SCENT)->L->33W->F->23W->L->23S
#[test]
fn move_robot_works_properly_skipping_instruction_due_to_stored_scent() {
    let mut grid = Grid::new(Coordinate { x: 5, y: 53 });
    grid.add_scent(Position {
        coordinate: Coordinate { x: 3, y: 3 },
        orientation: Orientation::North,
    });

    let service = RobotService::new(InstructionProcessor::new(grid));

    let position_command = PositionCommand {
        x: 0,
        y: 3,
        orientation: 'W',
    };
    let instructions_command = InstructionsCommand {
        command: "LLFFFLFLFL".to_string(),
    };

    let robot = service.move_robot(position_command, instructions_command);

    assert_eq!(robot.get_position().coordinate.x, 2);
    assert_eq!(robot.get_position().coordinate.y, 3);
    assert_eq!(robot.get_position().orientation, Orientation::South);
    assert!(!robot.is_lost())
}
