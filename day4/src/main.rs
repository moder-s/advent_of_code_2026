use std::time::Instant;

use day4::day4_task1_find_shortest_pattern;

fn main() {
    let content = include_str!("../assets/day4_input");
    let now = Instant::now();
    println!("Solving input for day 4 task 1");
    let result = content
        .lines()
        .map(day4_task1_find_shortest_pattern)
        .sum::<usize>();
    println!("Found {result} instructions");
    println!("Solving input for day 4 task 1");
    let input = content.replace('\n', ""); // Just no new lines
    let result = day4_task1_find_shortest_pattern(&input);
    println!("Found {result} instructions");
    let took = now.elapsed().as_micros();
    println!("It took {} ms and {} μs", took / 1000, took % 1000);
}
