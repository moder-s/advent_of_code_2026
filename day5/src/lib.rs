use std::collections::{HashSet, VecDeque};

use regex::Regex;

#[derive(Debug)]
enum FancyOperations {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    BKSP,
}

/// Sorry this is very messy \(-.-;)
/// Finds the sum of the possible unique result of three button presses
#[must_use]
pub fn day_5_task_1_find_sum_of_numbers_for_buttons(input: &str) -> u32 {
    let separator_regex = Regex::new(r"(?:^|\s?)\[([a-zA-Z0-9\*\/\->]{1,8})\](?:$|\s?)").unwrap();
    let number_regex = Regex::new(r"^\d+$").unwrap();
    let multiply_regex = Regex::new(r"^\*\d+$").unwrap();
    let divide_regex = Regex::new(r"^\/\d+$").unwrap();
    let replace_regex = Regex::new(r"^\d+\->\d+$").unwrap();
    let octal_regex = Regex::new(r"^oct$").unwrap();
    let bksp_regex = Regex::new(r"^bksp$").unwrap();
    let mut operations = vec![];
    for group in separator_regex.captures_iter(input) {
        let Some(found_match) = group.get(1) else {
            panic!("What?");
        };
        operations.push(found_match.as_str());
    }
    let operations = operations
        .iter()
        .map(|raw| {
            if bksp_regex.is_match(raw) {
                FancyOperations::BKSP
            } else if octal_regex.is_match(raw) {
                FancyOperations::Octal
            } else if replace_regex.is_match(raw) {
                let mut iter = raw.split("->").map(|t| t.parse::<u32>().unwrap());
                let (a, b) = (iter.next().unwrap(), iter.next().unwrap());
                FancyOperations::Replace(a, b)
            } else if divide_regex.is_match(raw) {
                let mut iter = raw.split("/");
                let _ = iter.next();
                let a = iter.next();
                FancyOperations::Divide(a.unwrap().parse().unwrap())
            } else if multiply_regex.is_match(raw) {
                let mut iter = raw.split("*");
                let _ = iter.next();
                let a = iter.next();
                FancyOperations::Multiply(a.unwrap().parse().unwrap())
            } else if number_regex.is_match(raw) {
                FancyOperations::Append(raw.parse().unwrap())
            } else {
                panic!("Cannot find operation {raw}")
            }
        })
        .collect::<Vec<_>>();
    // Create all possible triplets
    let mut triplets: Vec<Vec<&FancyOperations>> = vec![];
    let length = operations.len();
    for i in 0..length {
        for j in 0..length {
            for k in 0..length {
                let fist = &operations[i];
                let second = &operations[j];
                let third = &operations[k];
                triplets.push(vec![fist, second, third]);
            }
        }
    }
    // Sum
    triplets
        .iter()
        .map(calculate_triplet)
        .collect::<HashSet<u32>>()
        .iter()
        .sum::<u32>()
}

/// A bread first search for all possible solutions under 10k with any combination of buttons
#[must_use]
pub fn day_5_task_2_find_sum_of_numbers_for_buttons(input: &str) -> u32 {
    let separator_regex = Regex::new(r"(?:^|\s?)\[([a-zA-Z0-9\*\/\->]{1,8})\](?:$|\s?)").unwrap();
    let number_regex = Regex::new(r"^\d+$").unwrap();
    let multiply_regex = Regex::new(r"^\*\d+$").unwrap();
    let divide_regex = Regex::new(r"^\/\d+$").unwrap();
    let replace_regex = Regex::new(r"^\d+\->\d+$").unwrap();
    let octal_regex = Regex::new(r"^oct$").unwrap();
    let bksp_regex = Regex::new(r"^bksp$").unwrap();
    let mut operations = vec![];
    for group in separator_regex.captures_iter(input) {
        let Some(found_match) = group.get(1) else {
            panic!("What?");
        };
        operations.push(found_match.as_str());
    }
    let operations = operations
        .iter()
        .map(|raw| {
            if bksp_regex.is_match(raw) {
                FancyOperations::BKSP
            } else if octal_regex.is_match(raw) {
                FancyOperations::Octal
            } else if replace_regex.is_match(raw) {
                let mut iter = raw.split("->").map(|t| t.parse::<u32>().unwrap());
                let (a, b) = (iter.next().unwrap(), iter.next().unwrap());
                FancyOperations::Replace(a, b)
            } else if divide_regex.is_match(raw) {
                let mut iter = raw.split("/");
                let _ = iter.next();
                let a = iter.next();
                FancyOperations::Divide(a.unwrap().parse().unwrap())
            } else if multiply_regex.is_match(raw) {
                let mut iter = raw.split("*");
                let _ = iter.next();
                let a = iter.next();
                FancyOperations::Multiply(a.unwrap().parse().unwrap())
            } else if number_regex.is_match(raw) {
                FancyOperations::Append(raw.parse().unwrap())
            } else {
                panic!("Cannot find operation {raw}")
            }
        })
        .collect::<Vec<_>>();
    // Create all possible triplets
    // BFS
    let mut seen = HashSet::<u32>::new();
    let mut queue = VecDeque::<(u32, &FancyOperations)>::new();
    for operation in &operations {
        queue.push_back((0, operation));
    }
    while let Some(action) = queue.pop_front() {
        let value = action.0;
        let result: u32 = match action.1 {
            FancyOperations::Append(n) => (value * 10) + n,
            FancyOperations::Multiply(n) => n * value,
            FancyOperations::Divide(n) => value / n,
            FancyOperations::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            FancyOperations::Octal => format!("{:o}", value).parse().unwrap(),
            FancyOperations::BKSP => value / 10,
        };
        if result > 9999 {
            continue;
        }
        let new = seen.insert(result);
        if !new {
            continue;
        }
        for operation in &operations {
            queue.push_back((result, operation));
        }
    }
    seen.iter().sum()
}

fn calculate_triplet(triplet: &Vec<&FancyOperations>) -> u32 {
    let mut result = 0;
    for operation in triplet {
        match operation {
            FancyOperations::Append(n) => {
                result = (result * 10) + n;
            }
            FancyOperations::Multiply(n) => result = result * n,
            FancyOperations::Divide(n) => result = result / n,
            FancyOperations::Replace(a, b) => {
                result = result
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap()
            }
            FancyOperations::Octal => result = format!("{:o}", result).parse().unwrap(),
            FancyOperations::BKSP => result = result / 10,
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let input = String::from("[9] [*9] [/2] [1->9]  [oct] [bksp]");
        let result = day_5_task_1_find_sum_of_numbers_for_buttons(&input);
        assert_eq!(result, 4268);
    }
}
