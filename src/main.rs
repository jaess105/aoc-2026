use crate::{
    aoc::aoc_day::AocDayData, days::{day01::day01, day02::day02, day03::day03, day04::day04},
};

mod aoc;
mod days;

fn main() {
    let aocs: Vec<AocDayData> = vec![day01(), day02(), day03(), day04()];

    for aoc in aocs {
        aoc.solve();
    }
}
