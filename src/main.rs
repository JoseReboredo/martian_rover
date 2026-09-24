use martian_rover_rust::infrastructure::cli::martian_robots_command;

pub mod domain;

fn main() {
    martian_robots_command::run();
}
