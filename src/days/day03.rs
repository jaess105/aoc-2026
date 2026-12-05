use std::collections::{HashMap, HashSet};

use crate::aoc::aoc_day::AocDayData;

pub fn day03() -> AocDayData {
    AocDayData::new(03, "resources/day03.txt".to_string(), solve_a, solve_b)
}

fn solve_a(input: &str) -> i64 {
    let grid: HashMap<usize, HashSet<usize>> =
        input
            .split("\n")
            .enumerate()
            .fold(HashMap::new(), |mut acc, line| {
                acc.insert(
                    line.0,
                    line.1
                        .char_indices()
                        .filter(|(_, c)| *c == '#')
                        .map(|(idx, _)| idx)
                        .collect(),
                );
                acc
            });

    let mut square_count = 0;
    for (line_idx, line) in grid.iter() {
        for &tree_idx in line.iter() {
            // rest of line
            for &next_t in line.iter().filter(|&&t_idx| t_idx > tree_idx) {
                if let Some(tree_line) = grid.get(&(next_t - tree_idx + line_idx)) {
                    if tree_line.contains(&tree_idx) && tree_line.contains(&next_t) {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

fn solve_b(input: &str) -> i64 {
    let grid: HashMap<usize, HashSet<usize>> =
        input
            .split("\n")
            .enumerate()
            .fold(HashMap::new(), |mut acc, line| {
                acc.insert(
                    line.0,
                    line.1
                        .char_indices()
                        .filter(|(_, c)| *c == '#')
                        .map(|(idx, _)| idx)
                        .collect(),
                );
                acc
            });

    let mut square_count = 0;
    for (&a_0, a_line) in grid.iter() {
        for (&b_0, b_line) in grid
            .iter()
            .filter(|&(&next_line_idx, _)| next_line_idx >= a_0)
        {
            for &a_1 in a_line.iter() {
                // rest of line
                for &b_1 in b_line.iter().filter(|&&b_1| b_1 > a_1) {
                    let (diff_0, diff_1) = (-(a_0 as i64 - b_0 as i64), -(a_1 as i64 - b_1 as i64));
                    let (c_0, c_1) = (a_0 as i64 + diff_1, a_1 as i64 - diff_0);
                    let (d_0, d_1) = (c_0 as i64 + diff_0, c_1 as i64 + diff_1);
                    if c_0 >= 0
                        && c_1 >= 0
                        && d_0 >= 0
                        && d_1 >= 0
                        && grid
                            .get(&(c_0 as usize))
                            .map(|l| l.contains(&(c_1 as usize)))
                            .unwrap_or(false)
                        && grid
                            .get(&(d_0 as usize))
                            .map(|l| l.contains(&(d_1 as usize)))
                            .unwrap_or(false)
                    {
                        square_count += 1;
                    };
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "";

    #[test]
    fn test_b() {
        let a_test_inputs = vec![
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..",
                1,
            ),
            (
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
                6,
            ),
            (
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
                6,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ];

        for (input, dist) in a_test_inputs {
            let result = solve_a(input.into());
            assert_eq!(
                result, dist,
                "Get {result}, when expecting {dist} in\n\n{input}"
            );
        }
    }

    #[test]
    fn test_a() {
        let a_test_inputs = vec![
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#..#
.....
.....
.#..#
.....",
                1,
            ),
            (
                ".....
.....
.##..
.##..
.....",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                1,
            ),
            (
                "#..#
.##.
.##.
#..#",
                2,
            ),
            (
                "#...#
.....
..#.#
.....
#.#.#",
                2,
            ),
            (
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
                2,
            ),
            (
                ".##..
.##.#
.....
#.##.
..##.",
                2,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#",
                5,
            ),
            (
                "#####
#####
#####
#####
#####",
                30,
            ),
        ];

        for (input, dist) in a_test_inputs {
            let result = solve_a(input.into());
            assert_eq!(
                result, dist,
                "Get {result}, when expecting {dist} in\n\n{input}"
            );
        }
    }
}
