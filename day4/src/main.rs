use day4::day4_task1_find_shortest_pattern;

fn main() {
    let content = include_str!("../assets/day4_input");
    println!("Solving input for day 4 task 1");
    let result = content
        .lines()
        .map(|line| day4_task1_find_shortest_pattern(&line))
        .sum::<usize>();
    println!("Found {result} instructions");
    println!("Solving input for day 4 task 1");
    let input = content.replace("\n", ""); // Just no new lines
    let result = day4_task1_find_shortest_pattern(&input);
    println!("Found {result} instructions");
}
