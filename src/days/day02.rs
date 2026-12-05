use std::{collections::HashMap, net};

use crate::aoc::aoc_day::AocDayData;

pub fn day02() -> AocDayData {
    AocDayData::new(02, "resources/day02.txt".to_string(), solve_a, solve_b)
}

// waypoint order: roygbv
// The distance can be translated to:
// if destination > current position => + 6
// + (destintation position in the array) + 1
// - (src position in the array) - 1

fn solve_b(input: &str) -> i64 {
    let dc = DistanceCalc::new();

    let program = input.chars().fold(HashMap::new(), |mut acc, c| {
        acc.insert(c, acc.get(&c).unwrap_or(&0) + 1);
        acc
    });

    let order = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    let mut curr_pos = 'r';

    let mut traveled = 0;
    for n in order {
        match program.get(&n) {
            Some(&cnt) if cnt > 0 => {
                traveled += dc.get_dist(&curr_pos, &n);
                traveled += 6 * (cnt - 1);
            }
            _ => {
                continue;
            }
        };

        curr_pos = n;
    }

    traveled
}

fn solve_a(input: &str) -> i64 {
    let dc = DistanceCalc::new();

    let program = convert(input);

    let mut curr_pos = 'r';
    let mut traveled = 0;
    for destination in program {
        traveled += dc.get_dist(&curr_pos, &destination);
        curr_pos = destination;
    }

    traveled
}

struct DistanceCalc {
    dist: HashMap<char, i64>,
}

impl DistanceCalc {
    fn new() -> Self {
        Self {
            dist: dict! {
                'r': 1,
                'o': 2,
                'y': 3,
                'g': 4,
                'b': 5,
                'v': 6,
            },
        }
    }

    fn get_pos(&self, c: &char) -> i64 {
        *self.dist.get(c).unwrap()
    }

    fn get_dist(&self, curr_pos: &char, dest: &char) -> i64 {
        let (curr_pos, dest) = (self.get_pos(curr_pos), self.get_pos(&dest));
        (if curr_pos >= dest { 6 } else { 0 }) + dest - curr_pos
    }
}

fn convert(input: &str) -> Vec<char> {
    input.chars().collect()
}

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_b() {
        let b_test_inputs = vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, dist) in b_test_inputs {
            let result = solve_b(input.into());
            assert_eq!(result, dist);
        }
    }

    #[test]
    fn test_a() {
        let a_test_inputs = vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, dist) in a_test_inputs {
            let result = solve_a(input.into());
            assert_eq!(result, dist);
        }
    }
}
