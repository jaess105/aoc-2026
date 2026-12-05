use std::collections::{HashMap, HashSet};

use crate::aoc::aoc_day::AocDayData;

pub fn day05() -> AocDayData {
    AocDayData::new(05, "resources/day05.txt".to_string(), solve_a, solve_b)
}

fn solve_b(input: &str) -> i64 {
    let buttons = parse_buttons(input);

    let mut invalid_pairs = HashMap::<i64, HashSet<usize>>::new();
    let mut final_nums = HashSet::<i64>::new();

    let mut current_nums = HashSet::new();
    current_nums.insert(0);

    while current_nums.len() > 0 {
        let mut next_nums = HashSet::new();

        for num in current_nums.iter() {
            if final_nums.contains(num) {
                continue;
            }
            final_nums.insert(*num);

            let eligable_buttons: Vec<_> = match invalid_pairs.get(num) {
                Some(uneligable_buttons) => buttons
                    .iter()
                    .enumerate()
                    .filter(|(button_idx, _)| !uneligable_buttons.contains(button_idx))
                    .collect(),
                None => buttons.iter().enumerate().collect(),
            };

            for (button_idx, button) in eligable_buttons {
                let res = button.apply(*num);
                if res >= 10_000 || res == *num {
                    invalid_pairs.entry(*num).or_default().insert(button_idx);
                    continue;
                }
                next_nums.insert(res);
            }
        }

        current_nums = next_nums;
    }

    final_nums.iter().sum()
}

fn solve_a(input: &str) -> i64 {
    let buttons = parse_buttons(input);

    let mut current_nums = HashSet::new();
    current_nums.insert(0);

    for _ in 0..3 {
        let mut next_nums = HashSet::new();
        for button in buttons.iter() {
            for num in current_nums.iter() {
                next_nums.insert(button.apply(*num));
            }
        }
        current_nums = next_nums
    }

    current_nums.iter().sum()
}

fn parse_buttons(input: &str) -> Vec<Box<dyn Button>> {
    input
        .split(" ")
        .map(|inst| {
            let b: Box<dyn Button> = match inst {
                "[oct]" => Box::new(OctButton::default()),
                "[bksp]" => Box::new(BkspButton::default()),
                _ if inst.contains("*") => MultButton::new_dyn(
                    inst.strip_prefix("[*")
                        .unwrap()
                        .strip_suffix("]")
                        .unwrap()
                        .parse::<i64>()
                        .unwrap(),
                ),
                _ if inst.contains("/") => DivButton::new_dyn(
                    inst.strip_prefix("[/")
                        .unwrap()
                        .strip_suffix("]")
                        .unwrap()
                        .parse::<i64>()
                        .unwrap(),
                ),
                _ if inst.contains("->") => {
                    let nums = inst
                        .strip_prefix("[")
                        .unwrap()
                        .strip_suffix("]")
                        .unwrap()
                        .split("->")
                        .map(|num| num.parse::<i64>().unwrap())
                        .collect::<Vec<_>>();
                    ReplaceButton::new_dyn(nums[0], nums[1])
                }
                _ if inst.starts_with("[") => NumButton::new_dyn(
                    inst.strip_prefix("[")
                        .unwrap()
                        .strip_suffix("]")
                        .unwrap()
                        .parse::<i64>()
                        .expect(&format!("Could not parse {inst}")),
                ),
                _ => panic!(),
            };
            b
        })
        .collect()
}

// region: Buttons

/// [A]: When pressed, appends A to the displayed value.
/// (If the displayed value was 0, it is replaced with A instead.)
/// So, if the screen currently shows 0, pushing [3] once would change the value to 3,
/// and pushing it a second time would change the value to 33.
#[derive(Debug, Default)]
struct NumButton {
    num: i64,
}
impl NumButton {
    fn new_dyn(num: i64) -> Box<dyn Button> {
        Box::new(Self { num })
    }
}
impl Button for NumButton {
    fn apply(&self, prev: i64) -> i64 {
        if prev == 0 {
            self.num
        } else {
            prev * 10 + self.num
        }
    }
}

/// [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
#[derive(Debug, Default)]
struct MultButton {
    num: i64,
}
impl MultButton {
    fn new_dyn(num: i64) -> Box<dyn Button> {
        Box::new(Self { num })
    }
}
impl Button for MultButton {
    fn apply(&self, prev: i64) -> i64 {
        prev * self.num
    }
}
/// [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
#[derive(Debug, Default)]
struct DivButton {
    num: i64,
}
impl DivButton {
    fn new_dyn(num: i64) -> Box<dyn Button> {
        Box::new(Self { num })
    }
}
impl Button for DivButton {
    fn apply(&self, prev: i64) -> i64 {
        prev / self.num
    }
}

/// [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
#[derive(Debug, Default)]
struct ReplaceButton {
    num_a: i64,
    num_b: i64,
}
impl ReplaceButton {
    fn new_dyn(num_a: i64, num_b: i64) -> Box<dyn Button> {
        Box::new(Self { num_a, num_b })
    }
}
impl Button for ReplaceButton {
    fn apply(&self, prev: i64) -> i64 {
        let prev = prev
            .to_string()
            .replace(&self.num_a.to_string(), &self.num_b.to_string());
        prev.parse::<i64>().unwrap()
    }
}
/// [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
#[derive(Debug, Default)]
struct OctButton;
impl OctButton {
    fn new_dyn(num: i64) -> Box<dyn Button> {
        Box::new(Self {})
    }
}
impl Button for OctButton {
    fn apply(&self, prev: i64) -> i64 {
        format!("{prev:o}").parse::<i64>().unwrap()
    }
}

/// [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
#[derive(Debug, Default)]
struct BkspButton;
impl BkspButton {
    fn new_dyn(num: i64) -> Box<dyn Button> {
        Box::new(Self {})
    }
}
impl Button for BkspButton {
    fn apply(&self, prev: i64) -> i64 {
        prev / 10
    }
}

trait Button {
    fn apply(&self, prev: i64) -> i64;
}

// endregion

#[cfg(test)]
mod tests {
    use super::solve_a;
    use super::solve_b;

    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_b() {
        let result = solve_b(TEST_INPUT.into());
        assert_eq!(result, 35332647);
    }

    #[test]
    fn test_a() {
        let result = solve_a(TEST_INPUT.into());
        assert_eq!(result, 4268);
    }
}
