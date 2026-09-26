use martian_rover_rust::infrastructure::cli::martian_robots_command;

pub mod domain;

fn main() {
    if let Err(e) = martian_robots_command::run() {
        println!("Error: {}", e);
        std::process::exit(1);
    }
}
