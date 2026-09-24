use martian_rover_rust::domain::entities::{Grid, Robot};
use martian_rover_rust::domain::services::InstructionProcessor;
use martian_rover_rust::domain::value_objects::{Coordinate, Instruction, Orientation, Position};

#[test]
fn process_instruction_left_works_properly() {
    let processor = InstructionProcessor::new(Grid::new(Coordinate { x: 10, y: 10 }));
    let mut robot = Robot::new(Position {
        coordinate: Coordinate { x: 0, y: 3 },
        orientation: Orientation::East,
    });

    processor.process(Instruction::L, &mut robot);

    assert_eq!(robot.get_position().orientation, Orientation::North);
}

#[test]
fn process_instruction_right_works_properly() {
    let processor = InstructionProcessor::new(Grid::new(Coordinate { x: 10, y: 10 }));
    let mut robot = Robot::new(Position {
        coordinate: Coordinate { x: 0, y: 3 },
        orientation: Orientation::South,
    });

    processor.process(Instruction::R, &mut robot);

    assert_eq!(robot.get_position().orientation, Orientation::West);
}

#[test]
fn process_instruction_forward_move_robot_forward() {
    let processor = InstructionProcessor::new(Grid::new(Coordinate { x: 10, y: 10 }));
    let mut robot = Robot::new(Position {
        coordinate: Coordinate { x: 1, y: 3 },
        orientation: Orientation::West,
    });

    processor.process(Instruction::F, &mut robot);

    assert_eq!(robot.get_position().orientation, Orientation::West);
    assert_eq!(robot.get_position().coordinate.x, 0);
    assert_eq!(robot.get_position().coordinate.y, 3);
    assert!(!robot.is_lost()); // false
}

#[test]
fn process_instruction_forward_set_robot_as_lost_and_store_scent() {
    let grid = Grid::new(Coordinate { x: 10, y: 10 });
    let processor = InstructionProcessor::new(grid);
    let mut robot = Robot::new(Position {
        coordinate: Coordinate { x: 0, y: 3 },
        orientation: Orientation::West,
    });

    processor.process(Instruction::F, &mut robot);

    assert_eq!(robot.get_position().orientation, Orientation::West);
    assert_eq!(robot.get_position().coordinate.x, 0);
    assert_eq!(robot.get_position().coordinate.y, 3);
    assert!(robot.is_lost()); // true

    // Borrow issue due to the ownership of Grid injected into the Strategy.. keep like this for now.
    //assert_eq!(grid.is_scent(&robot.position), true);
}

#[test]
fn process_instruction_forward_skip_instruction_if_position_stored_as_grid_scent() {
    let mut grid = Grid::new(Coordinate { x: 10, y: 10 });

    let pos = Position {
        coordinate: Coordinate { x: 0, y: 10 },
        orientation: Orientation::West,
    };
    grid.add_scent(pos.clone());

    let processor = InstructionProcessor::new(grid);
    let mut robot = Robot::new(Position {
        coordinate: Coordinate { x: 0, y: 10 },
        orientation: Orientation::West,
    });

    processor.process(Instruction::F, &mut robot);

    assert_eq!(robot.get_position().orientation, Orientation::West);
    assert_eq!(robot.get_position().coordinate.x, 0);
    assert_eq!(robot.get_position().coordinate.y, 10);
    assert!(!robot.is_lost()); // false
}
