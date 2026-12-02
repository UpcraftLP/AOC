use crate::util::read_inputs;
use itertools::Itertools;

pub(crate) fn run() -> rootcause::Result<()> {
    let inputs = read_inputs(1)?
        .iter()
        .filter_map(|s| s.parse::<u16>().ok())
        .collect_vec();

    let counts = inputs.iter().counts();

    let result: u32 = counts
        .iter()
        .sorted_by(|&(_, v1), &(_, v2)| v1.cmp(v2))
        .rev()
        .take(3)
        .map(|(&&k, _)| k as u32)
        .product();

    println!("Day 1 Part 1: {result}");

    // ---------------------------------------

    let result: u32 = counts
        .iter()
        .sorted_by(|&(_, v1), &(_, v2)| v1.cmp(v2))
        .take(3)
        .map(|(&&k, _)| k as u32)
        .product();

    println!("Day 1 Part 2: {result}");

    Ok(())
}
