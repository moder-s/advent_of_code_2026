use day4::{
    day_5_task_1_find_sum_of_numbers_for_buttons, day_5_task_2_find_sum_of_numbers_for_buttons,
};

fn main() {
    let content = include_str!("../assets/day5_input");
    println!("Gettign result for task 1");
    let result = day_5_task_1_find_sum_of_numbers_for_buttons(content);
    println!("The result is {result}");
    println!("Gettign result for task 2");
    let result = day_5_task_2_find_sum_of_numbers_for_buttons(content);
    println!("The result is {result}");
}
