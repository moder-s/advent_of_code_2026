use day7::day_7_task_1_find_shovel;

fn main() {
    let input = include_str!("../assets/day7_input");
    println!("Getting a shovel for day two");
    let result = day_7_task_1_find_shovel(&input, "SHOVEL");
    println!("Found at {result}");
    println!("Getting quantum uncertainty");
    let result = day_7_task_1_find_shovel(&input, "X");
    println!("Found at {result}");
}
