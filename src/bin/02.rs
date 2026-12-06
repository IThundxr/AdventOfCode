use itertools::Itertools;

advent_of_code::solution!(2);

const PATTERN: &str = "roygbv";

pub fn part_one(input: &str) -> Option<u64> {
    let program = input.trim().chars();

    let mut total_moves = 0;
    let mut current_color = 'r';
    for next in program {
        let next_pos = PATTERN.find(next).map(|i| i as i64).unwrap();
        let current_pos = PATTERN.find(current_color).map(|i| i as i64).unwrap();

        let mut diff = next_pos - current_pos;
        if diff <= 0 {
            diff += PATTERN.len() as i64
        }

        current_color = next;
        total_moves += diff;
    }

    Some(total_moves as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = input.trim()
        .chars()
        .sorted_by(|&a, &b| {
            fn get_diff(c: char) -> i64 {
                let pos = PATTERN.find(c).unwrap() as i64;
                let r = PATTERN.find('r').unwrap() as i64;

                let mut diff = pos - r;
                if diff <= 0 {
                    diff += PATTERN.len() as i64;
                }

                diff
            }
            get_diff(b).cmp(&get_diff(a))
        })
        .collect_vec();

    let mut total_moves = 0;
    let mut current_color = 'r';
    for next in program {
        let next_pos = PATTERN.find(next).map(|i| i as i64).unwrap();
        let current_pos = PATTERN.find(current_color).map(|i| i as i64).unwrap();

        let mut diff = next_pos - current_pos;
        if diff <= 0 {
            diff += PATTERN.len() as i64
        }

        current_color = next;
        total_moves += diff;
    }

    Some(total_moves as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    use test_case::test_case;

    #[test_case("obbvb", 16)]
    #[test_case("roygbv", 11)]
    #[test_case("vbgyor", 30)]
    #[test_case("vvvvvv", 35)]
    fn test_part_one(input: &str, expected: u64) {
        let result = part_one(input);
        assert_eq!(result, Some(expected));
    }

    #[test_case("rybryb", 32)]
    #[test_case("vrvbvg", 33)]
    #[test_case("groovyyoyo", 55)]
    #[test_case("roygbvroygbvroygbv", 103)]
    fn test_part_two(input: &str, expected: u64) {
        let result = part_two(input);
        assert_eq!(result, Some(expected));
    }
}
