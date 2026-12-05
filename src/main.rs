use crate::{
    aoc::aoc_day::AocDayData, days::{day01::day01, day02::day02},
};

mod aoc;
mod days;

fn main() {
    let aocs: Vec<AocDayData> = vec![day01(), day02()];

    for aoc in aocs {
        aoc.solve();
    }
}
