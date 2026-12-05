use crate::aoc::aoc_day::AocDayData;

pub fn day01() -> AocDayData {
    AocDayData::new(01, "resources/day01".to_string(), solve_a, solve_b)
}

fn solve_b(input: &str) -> i64 {
    0
}

fn solve_a(input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_b() {
        let result = solve_b(TEST_INPUT.into());
        
        // assert_eq!(result, 4174379265);
    }

    #[test]
    fn test_a() {
        let result = solve_a(TEST_INPUT.into());
        assert_eq!(result, 186276);
    }
}
