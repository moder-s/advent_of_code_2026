use day1::day1_task1_find_most_common_ids;

fn main() -> std::io::Result<()> {
    let content = std::fs::read_to_string("assets/day1_task1_input")?;
    println!("Day 1 - Task 1: Find top three ids and multiply");
    let numbers = content
        .lines()
        .map(|line| line.parse::<u32>())
        .flatten()
        .collect::<Vec<u32>>();
    let top_three = day1_task1_find_most_common_ids(&numbers);
    let code = top_three.into_iter().fold(1, |accu, number| accu * number);
    println!("The Code for day 1 task 1 is {code}");
    Ok(())
}
