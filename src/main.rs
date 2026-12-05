use crate::{
    aoc::aoc_day::AocDayData, days::day01::day01,
};

mod aoc;
mod days;

fn main() {
    let aocs: Vec<AocDayData> = vec![day01()];

    for aoc in aocs {
        aoc.solve();
    }
}
