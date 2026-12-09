use day6::{day_6_task_1_find_the_light_in_the_middle, day_6_task_2_find_2026};

fn main() {
    let input = include_str!("../assets/day6_input");
    println!("Solving task 1");
    let result = day_6_task_1_find_the_light_in_the_middle(&input);
    println!("The middle is {result}");
    println!("Solving task 2");
    let result = day_6_task_2_find_2026(&input);
    println!("2026 is {result}");
}
