use std::collections::HashSet;

/// Finds the shortes instruction length to get to the barcode for advent of code day 4
#[must_use]
pub fn day4_task1_find_shortest_pattern(input: &str) -> usize {
    'outer: for i in 1..=input.len() {
        let mut accu: Vec<Vec<char>> = vec![];
        for _ in 0..i {
            accu.push(Vec::new());
        }
        let accu = input.chars().enumerate().fold(accu, |mut accu, pair| {
            accu[pair.0 % (i)].push(pair.1);
            accu
        });
        for pattern in &accu {
            let iter = pattern.iter().filter(|pattern| pattern.is_alphabetic());
            let set = iter.collect::<HashSet<_>>();
            if set.len() > 1 {
                continue 'outer;
            }
        }
        return accu.len();
    }
    input.len()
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
