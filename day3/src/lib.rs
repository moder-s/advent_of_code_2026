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

#[must_use]
pub fn create_grid_from_input(input: &str) -> Grid {
    let count = input.len();
    let row_count = input.lines().count();
    let column_count = input.lines().next().unwrap_or("").len();
    let grid = input
        .lines()
        .flat_map(|line| line.chars())
        .map(|c| match c {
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
}
