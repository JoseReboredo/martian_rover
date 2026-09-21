use martian_rover_rust::domain::entities::Robot;
use martian_rover_rust::domain::services::InstructionProcessor;
use martian_rover_rust::domain::value_objects::{Coordinate, Instruction, Orientation, Position};

#[test]
fn process_instruction_left_works_properly() {
    let processor = InstructionProcessor::new();
    let mut robot = Robot::new(
        Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::East }
    );

    processor.process(Instruction::L, &mut robot);

    assert_eq!(robot.position.orientation, Orientation::North);
}


#[test]
fn process_instruction_right_works_properly() {
    let processor = InstructionProcessor::new();
    let mut robot = Robot::new(
        Position { coordinate: Coordinate{x: 0, y: 3}, orientation: Orientation::South }
    );

    processor.process(Instruction::R, &mut robot);

    assert_eq!(robot.position.orientation, Orientation::West);
}
