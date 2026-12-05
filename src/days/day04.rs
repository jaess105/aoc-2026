use crate::aoc::aoc_day::AocDayData;

pub fn day04() -> AocDayData {
    AocDayData::new(04, "resources/day04.txt".to_string(), solve_a, solve_b)
}

fn solve_b(input: &str) -> i64 {
    let input = input.split("\n").collect::<String>();
    solve_a(&input)
}

fn solve_a(input: &str) -> i64 {
    fn try_match(s: &str, matcher: &Vec<char>) -> Option<i64> {
        let mut matcher = matcher.clone();
        let matcher_len = matcher.len();

        for (idx, c) in s.char_indices() {
            let matcher_idx = idx % matcher_len;
            let cur_c = matcher[matcher_idx];
            if c == '?' || c == cur_c {
                continue;
            } else if cur_c == '?' {
                matcher[matcher_idx] = c;
            } else {
                return None;
            }
        }

        Some(matcher.len() as i64)
    }
    fn match_line(line: &str, matcher: &mut Vec<char>) -> i64 {
        for c in line.chars() {
            let debug = format!("{matcher:?}");
            if matcher.len() > 0 && (matcher[0] == '?' || matcher[0] == c || c == '?') {
                if let Some(len) = try_match(line, &matcher) {
                    return len;
                }
            }
            matcher.push(c);
        }
        line.len() as i64
    }

    let lines: Vec<_> = input.split("\n").collect();

    let mut matcher = Vec::new();
    let mut instructions_lengths = 0;
    for line in lines {
        instructions_lengths += match_line(line, &mut matcher);
        matcher.clear();
    }

    instructions_lengths
}

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    #[test]
    fn test_b() {
        let b_test_inputs = vec![(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
            16,
        )];

        for (input, dist) in b_test_inputs {
            let result = solve_b(input.into());
            assert_eq!(result, dist);
        }
    }

    #[test]
    fn test_a() {
        let a_test_inputs = vec![
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            (
                "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???",
                16,
            ),
        ];

        for (input, dist) in a_test_inputs {
            let result = solve_a(input.into());
            assert_eq!(result, dist);
        }
    }
}
