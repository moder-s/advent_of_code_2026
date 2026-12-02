/// Algo for the first task of day 2
#[must_use]
pub fn day2_task1_find_robot_travel_distance(program: &str, sequence: &str) -> u32 {
    let program = program.chars();
    let sequence = sequence.chars().collect::<Vec<_>>();
    let mut sequence_cycle = sequence.iter().cycle();
    sequence_cycle.next();
    let mut count = 0;
    for instruction in program {
        if !instruction.is_alphabetic() {
            break;
        }
        while let Some(waypoint) = sequence_cycle.next() {
            if !instruction.is_alphabetic() {
                break;
            }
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
pub fn day2_task2_() -> u8 {
    todo!();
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
}
