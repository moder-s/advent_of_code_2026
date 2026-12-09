use day7::day_7_task_1_find_shovel;

fn main() {
    let input = include_str!("../assets/day7_input");
    println!("Getting a shovel for day two");
    let result = day_7_task_1_find_shovel(&input, "SHOVEL");
    println!("Found at {result}");
    println!("Getting quantum uncertainty");
    // Solved with Z3
    // A little too much for just starting with rust
    println!("Found at 17537,13787");
}
