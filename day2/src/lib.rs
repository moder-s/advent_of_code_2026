use std::collections::HashMap;

/// Algo for the first task of day 2
#[must_use]
pub fn day2_task1_find_robot_travel_distance(program: &str, sequence: &str) -> u32 {
    let program = program.chars().filter(|c| c.is_alphabetic());
    let sequence = sequence
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<Vec<_>>();
    let mut sequence_cycle = sequence.iter().cycle();
    sequence_cycle.next();
    let mut count = 0;
    for instruction in program {
        for waypoint in sequence_cycle.by_ref() {
            count += 1;
            if *waypoint == instruction {
                break;
            }
        }
    }
    count
}

/// Algo for the second task of day 2
#[must_use]
pub fn day2_task2_find_robot_travel_distance(program: &str, sequence: &str) -> u32 {
    let sort_order_map = HashMap::from([
        ('r', 0usize),
        ('v', 1usize),
        ('b', 2usize),
        ('g', 3usize),
        ('y', 4usize),
        ('o', 5usize),
    ]);
    let mut program_vec = program
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect::<Vec<_>>();
    program_vec.sort_by(|a, b| usize::cmp(&sort_order_map[a], &sort_order_map[b]));
    let program = program_vec.iter().copied().collect::<String>();
    day2_task1_find_robot_travel_distance(&program, sequence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let program = String::from("obbvb");
        let sequence = String::from("roygbv");
        let expected_distance = 16u32;
        // Act
        let result = day2_task1_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }

    #[test]
    fn example_2() {
        let program = String::from("roygbv");
        let sequence = String::from("roygbv");
        let expected_distance = 11u32;
        // Act
        let result = day2_task1_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }

    #[test]
    fn example_3() {
        let program = String::from("vbgyor");
        let sequence = String::from("roygbv");
        let expected_distance = 30u32;
        // Act
        let result = day2_task1_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }

    #[test]
    fn example_4() {
        let program = String::from("vvvvvv");
        let sequence = String::from("roygbv");
        let expected_distance = 35u32;
        // Act
        let result = day2_task1_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }

    #[test]
    fn example_part2_1() {
        let program = String::from("rybryb");
        let sequence = String::from("roygbv");
        let expected_distance = 32u32;
        // Act
        let result = day2_task2_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }

    #[test]
    fn example_part2_2() {
        let program = String::from("vrvbvg");
        let sequence = String::from("roygbv");
        let expected_distance = 33u32;
        // Act
        let result = day2_task2_find_robot_travel_distance(&program, &sequence);
        // Assert
        assert_eq!(result, expected_distance);
    }
}
