/// Finds the shortes instruction length to get to the barcode for advent of code day 4
#[must_use]
pub fn day4_task1_find_shortest_pattern(input: &str) -> usize {
    let chars = input.chars().collect::<Vec<char>>();
    'outer: for i in 1..=input.len() {
        let mut accu: Vec<Option<char>> = vec![None; i];
        for (index, &value) in chars.iter().enumerate() {
            if !value.is_alphabetic() {
                continue;
            }
            match accu[index % i] {
                Some(checked) => {
                    if checked != value {
                        continue 'outer;
                    }
                }
                None => accu[index % i] = Some(value),
            }
        }
        return i;
    }
    input.len()
}

pub fn day4_task1_find_shortest_pattern_from_bytes(input: &str) -> usize {
    let chars = input.as_bytes();
    let length = chars.len();
    'outer: for i in 1..=length {
        let mut byte_accu = vec![0u8; i];
        for (index, &value) in chars.iter().enumerate() {
            if !value.is_ascii_alphabetic() {
                continue;
            }

            match byte_accu[index % i] {
                0u8 => byte_accu[index % i] = value,
                checked => {
                    if checked != value {
                        continue 'outer;
                    }
                }
            }
        }
        return i;
    }
    length
}

// Note: Task 2 is just task one with different input.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1_example_1() {
        let input = String::from("rgbrgbrgb");
        let result = day4_task1_find_shortest_pattern(&input);
        assert_eq!(result, 3);
    }

    #[test]
    fn task1_example_2() {
        let input = String::from("?rv");
        let result = day4_task1_find_shortest_pattern(&input);
        assert_eq!(result, 2);
    }

    #[test]
    fn task1_example_3() {
        let input = String::from("o??v???y");
        let result = day4_task1_find_shortest_pattern(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn task1_example_4() {
        let input = String::from("??bg?v??");
        let result = day4_task1_find_shortest_pattern(&input);
        assert_eq!(result, 4);
    }

    #[test]
    fn task1_example_5() {
        let input = String::from("??b????");
        let result = day4_task1_find_shortest_pattern(&input);
        assert_eq!(result, 1);
    }
}
