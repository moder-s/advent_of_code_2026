use day3::{
    create_grid_from_input, day3_task1_find_number_off_squares, day3_task2_find_number_off_squares,
};

fn main() -> std::io::Result<()> {
    let content = std::fs::read_to_string("assets/day3_input")?;
    println!("Counting tree squares for day3 task 1");
    let grid = create_grid_from_input(&content);
    let result = day3_task1_find_number_off_squares(&grid);
    println!("There are {result} tree squares");
    println!("Counting tree squares for day3 task 2");
    let result = day3_task2_find_number_off_squares(&grid);
    println!("There are {result} tree squares");
    Ok(())
}
