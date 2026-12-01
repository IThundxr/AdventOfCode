use itertools::Itertools;
use std::cmp;
use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut count: HashMap<u64, isize> = HashMap::new();

    let numbers = input
        .trim()
        .split('\n')
        .filter_map(|s| s.parse::<u64>().ok())
        .collect::<Vec<_>>();

    for number in numbers {
        count.entry(number).and_modify(|e| *e += 1).or_insert(1);
    }

    let answer = count
        .iter()
        .sorted_by_key(|a| cmp::Reverse(a.1)) // Sort by most frequently occurring
        .get(0..3) // Get the first 3 results
        .map(|r| r.0) // Drop the count field
        .product::<u64>(); // And then multiply :)

    Some(answer)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut count: HashMap<u64, isize> = HashMap::new();

    let numbers = input
        .trim()
        .split('\n')
        .filter_map(|s| s.parse::<u64>().ok())
        .collect::<Vec<_>>();

    for number in numbers {
        count.entry(number).and_modify(|e| *e += 1).or_insert(1);
    }

    let answer = count
        .iter()
        .sorted_by_key(|a| a.1) // Sort by least frequently occurring
        .get(0..3) // Get the first 3 results
        .map(|r| r.0) // Drop the count field
        .product::<u64>(); // And then multiply :)

    Some(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
