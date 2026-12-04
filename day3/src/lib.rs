pub enum GridType {
    Tree,
    Empty,
}

pub struct Grid {
    values: Vec<GridType>,
    count: usize,
    row_count: usize,
    column_count: usize,
}

impl Grid {
    fn is_tree(&self, index: usize) -> bool {
        if index >= self.values.len() {
            false
        } else {
            match self.values[index] {
                GridType::Tree => true,
                GridType::Empty => false,
            }
        }
    }
}

/// Finds to number of squares created by for 4 trees on the map
/// Goes through the indicies and then grows to bottom right as a square and counts all hits
#[must_use]
pub fn day3_task1_find_number_off_squares(grid: &Grid) -> u32 {
    let mut count = 0;
    for top_left_index in 0..grid.count {
        if !grid.is_tree(top_left_index) {
            continue;
        }
        let row = top_left_index / grid.column_count;
        let colum = top_left_index % grid.column_count;
        let mut offset = 1usize;
        while row + offset < grid.row_count && colum + offset < grid.column_count {
            let top_right_index = (row * grid.column_count) + (colum + offset);
            let bottom_right_index = ((row + offset) * grid.column_count) + (colum + offset);
            let bottom_left_index = ((row + offset) * grid.column_count) + (colum);
            if grid.is_tree(top_right_index)
                && grid.is_tree(bottom_right_index)
                && grid.is_tree(bottom_left_index)
            {
                count += 1; // Found a square
            }
            offset += 1;
        }
    }
    count
}

/// Finds the number of squares created by for 4 trees on the map like task 1, but allows rotation
#[must_use]
pub fn day3_task2_find_number_off_squares(grid: &Grid) -> u32 {
    let mut count = 0;
    for top_left_index in 0..grid.count {
        if !grid.is_tree(top_left_index) {
            continue;
        }
        let row = top_left_index / grid.column_count;
        let colum = top_left_index % grid.column_count;
        let mut offset = 1usize;
        while offset + row < grid.row_count {
            for rotation in 0..offset {
                if colum < rotation {
                    break; // bottom left will go outside the grid
                }
                if colum + offset - rotation >= grid.column_count {
                    continue; // right is outside the grid, but might move in
                }
                if colum - rotation >= colum + offset - (2 * rotation) {
                    break; // bottom right will be more left then bottom left
                }
                let top_right_index =
                    ((row + rotation) * grid.column_count) + (colum + offset - rotation);
                if !grid.is_tree(top_right_index) {
                    continue;
                }
                let bottom_right_index =
                    ((row + offset) * grid.column_count) + (colum + offset - (2 * rotation));
                if !grid.is_tree(bottom_right_index) {
                    continue;
                }
                let bottom_left_index =
                    ((row + offset - rotation) * grid.column_count) + (colum - rotation);
                if !grid.is_tree(bottom_left_index) {
                    continue;
                }
                count += 1;
            }
            offset += 1;
        }
    }
    count
}

#[must_use]
pub fn create_grid_from_input(input: &str) -> Grid {
    let count = input.len();
    let row_count = input.lines().count();
    let column_count = input.lines().next().unwrap_or("").len();
    let grid = input
        .lines()
        .flat_map(|line| line.chars())
        .enumerate()
        .map(|c| match c.1 {
            '#' => GridType::Tree,
            _ => GridType::Empty,
        })
        .collect::<Vec<_>>();
    Grid {
        values: grid,
        count,
        row_count,
        column_count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let input = "
#...#
.....
.....
.....
#...#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn example_2() {
        let input = "
.#..#
.....
.....
.#..#
.....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn example_3() {
        let input = "
.....
.....
.##..
.##..
.....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn example_4() {
        let input = "
#.###
.##.#
##.##
.#.#.
.##.#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn example_5() {
        let input = "
#..#
.##.
.##.
#..#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 2);
    }

    #[test]
    fn example_6() {
        let input = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 2);
    }

    #[test]
    fn example_7() {
        let input = "
.##..
.##.#
.....
#.##.
..##.
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 2);
    }

    #[test]
    fn example_8() {
        let input = "
#.#.#
.....
#.#.#
.....
#.#.#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 5);
    }

    #[test]
    fn example_9() {
        let input = "
#####
#####
#####
#####
#####
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task1_find_number_off_squares(&grid);
        //
        assert_eq!(result, 30);
    }

    //*********\
    //* Task 2 *
    //*********/
    #[test]
    fn task_2_example_1() {
        let input = "
#...#
.....
.....
.....
#...#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_2() {
        let input = "
.#..#
.....
.....
.#..#
.....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_3() {
        let input = "
.....
.....
.##..
.##..
.....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_5() {
        let input = "
#..#
.##.
.##.
#..#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 2);
    }

    #[test]
    fn task_2_example_8() {
        let input = "
#.#.#
.....
#.#.#
.....
#.#.#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 6);
    }

    #[test]
    fn task_2_example_9_b() {
        let input = "
.##
.##
...
"
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_9() {
        let input = "
###
###
###
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 6);
    }

    #[test]
    fn task_2_example_10() {
        let input = "
.#...
....#
.....
#....
...#.
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_11() {
        let input = "
..#..
.....
#...#
.....
..#..
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_12() {
        let input = "
....#..
.......
#......
.......
......#
.......
..#....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_13() {
        let input = "
....#..
.......
#......
.......
......#
.......
..#....
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 1);
    }

    #[test]
    fn task_2_example_14() {
        let input = "
#.###
.##.#
##.##
.#.#.
.##.#
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 5);
    }

    #[test]
    fn task_2_example_15() {
        let input = "
#######
#######
#######
#######
#######
#######
#######
        "
        .trim()
        .to_string();
        // Act
        let grid = create_grid_from_input(&input);
        let result = day3_task2_find_number_off_squares(&grid);
        //
        assert_eq!(result, 196);
    }
}
