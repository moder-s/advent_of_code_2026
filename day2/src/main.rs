use day2::{day2_task1_find_robot_travel_distance, day2_task2_find_robot_travel_distance};

fn main() -> std::io::Result<()> {
    let content = std::fs::read_to_string("assets/day2_input")?;
    let sequence = String::from("roygbv");
    println!("Geting result for day 2 task 1");
    let result = day2_task1_find_robot_travel_distance(&content, &sequence);
    println!("It takes {result} steps");
    println!("Geting result for day 2 task 2");
    let result = day2_task2_find_robot_travel_distance(&content, &sequence);
    println!("It takes {result} steps");
    Ok(())
}
