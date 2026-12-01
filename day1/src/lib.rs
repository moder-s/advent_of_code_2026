use std::collections::HashMap;

// Algorithm for day1 task 1. Finds the three most common numbers in given vector
pub fn day1_task1_find_most_common_ids(numbers: &Vec<u32>) -> Vec<u32> {
    let mut map = HashMap::<u32, u32>::new();
    numbers.iter().for_each(|&number| {
        let count = *map.entry(number).or_default();
        map.insert(number, count + 1);
    });
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| b.1.cmp(a.1));
    entries
        .into_iter()
        .map(|pair| *pair.0)
        .take(3)
        .collect::<Vec<u32>>()
}

// Algorithm for day1 task 2. Finds the three least  common numbers in given vector
pub fn day1_task2_find_least_common_ids(numbers: &Vec<u32>) -> Vec<u32> {
    let mut map = HashMap::<u32, u32>::new();
    numbers.iter().for_each(|&number| {
        let count = *map.entry(number).or_default();
        map.insert(number, count + 1);
    });
    let mut entries: Vec<_> = map.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));
    entries
        .into_iter()
        .map(|pair| *pair.0)
        .take(3)
        .collect::<Vec<u32>>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_task_1() {
        let expected = vec![57u32, 43, 76];
        let numbers = vec![
            57u32, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = day1_task1_find_most_common_ids(&numbers);
        assert_eq!(expected, result);
    }

    #[test]
    fn example_task_2() {
        let expected = vec![55u32, 45, 78];
        let numbers = vec![
            57u32, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = day1_task2_find_least_common_ids(&numbers);
        assert_eq!(expected, result);
    }
}
