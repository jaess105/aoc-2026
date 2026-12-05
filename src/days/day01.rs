use std::collections::HashMap;

use crate::aoc::aoc_day::AocDayData;

pub fn day01() -> AocDayData {
    AocDayData::new(01, "resources/day01.txt".to_string(), solve_a, solve_b)
}

fn solve_b(input: &str) -> i64 {
    // simple approach with dict
    let input = convert(input);

    let freq = input.iter().fold(HashMap::new(), |mut acc, next| {
        acc.insert(next, acc.get(next).unwrap_or(&0_i32) + 1);
        acc
    });

    let mut min3 = freq
        .iter()
        .take(3)
        .map(|(k, v)| (**k, *v))
        .collect::<Vec<_>>();
    min3.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));

    for (&&k, &v) in freq.iter().skip(3) {
        let mut idx = 3;
        if min3[2].1 > v {
            idx = 2;
            if min3[1].1 > v {
                idx = 1;
                if min3[0].1 > v {
                    idx = 0
                }
            }
        }

        let mut cur_t = (k, v);
        for idx in idx..=2 {
            let old_t = min3[idx];
            min3[idx] = cur_t;
            cur_t = old_t;
        }
    }

    min3.iter().fold(1, |acc, next| acc * next.0)
}

fn solve_a(input: &str) -> i64 {
    // simple approach with dict
    let input = convert(input);

    let freq = input.iter().fold(HashMap::new(), |mut acc, next| {
        acc.insert(next, acc.get(next).unwrap_or(&0_i32) + 1);
        acc
    });

    let mut max3 = freq
        .iter()
        .take(3)
        .map(|(k, v)| (**k, *v))
        .collect::<Vec<_>>();
    max3.sort_by(|(_, v1), (_, v2)| v1.cmp(v2));

    for (&&k, &v) in freq.iter().skip(3) {
        let mut idx = 3;
        if max3[2].1 < v {
            idx = 2;
            if max3[1].1 < v {
                idx = 1;
                if max3[0].1 < v {
                    idx = 0
                }
            }
        }

        let mut cur_t = (k, v);
        for idx in idx..=2 {
            let old_t = max3[idx];
            max3[idx] = cur_t;
            cur_t = old_t;
        }
    }

    max3.iter().fold(1, |acc, next| acc * next.0)
}

fn convert(input: &str) -> Vec<i64> {
    input
        .split("\n")
        .map(|s| s.trim())
        .map(|n| n.parse::<i64>().unwrap())
        .collect()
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
        assert_eq!(result, 193050);
    }

    #[test]
    fn test_a() {
        let result = solve_a(TEST_INPUT.into());
        assert_eq!(result, 186276);
    }
}
