use crate::util::read_inputs;
use itertools::Itertools;
use rootcause::bail;
use std::cmp::Ordering;
use strum::EnumCount;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, EnumCount)]
#[repr(u8)]
enum Waypoints {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Waypoints {
    type Error = rootcause::Report;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Waypoints::Red,
            'o' => Waypoints::Orange,
            'y' => Waypoints::Yellow,
            'g' => Waypoints::Green,
            'b' => Waypoints::Blue,
            'v' => Waypoints::Violet,
            x => bail!("Unknown waypoint: {x}"),
        })
    }
}

pub(crate) fn run() -> rootcause::Result<()> {
    let program = read_inputs(2)?
        .first()
        .expect("No program provided")
        .chars()
        .map(|s| Waypoints::try_from(s).expect("Invalid instruction"))
        .collect_vec();

    let move_robot = |current: Waypoints, instruction: Waypoints| match instruction.cmp(&current) {
        Ordering::Less => Waypoints::COUNT as u32 - current as u32 + instruction as u32,
        Ordering::Equal => Waypoints::COUNT as u32,
        Ordering::Greater => instruction as u32 - current as u32,
    };

    let mut travelled: u32 = 0;
    let mut current_pos = Waypoints::Red;
    for instruction in program.clone() {
        travelled += move_robot(current_pos, instruction);
        current_pos = instruction;
    }

    println!("Day 2 Part 1: {travelled}");

    // ---------------------------------------

    #[derive(Ord, PartialOrd, Eq, PartialEq)]
    enum LongestDistanceWaypoints {
        Red,
        Violet,
        Blue,
        Green,
        Yellow,
        Orange,
    }

    impl From<&Waypoints> for LongestDistanceWaypoints {
        fn from(value: &Waypoints) -> Self {
            match value {
                Waypoints::Red => Self::Red,
                Waypoints::Orange => Self::Orange,
                Waypoints::Yellow => Self::Yellow,
                Waypoints::Green => Self::Green,
                Waypoints::Blue => Self::Blue,
                Waypoints::Violet => Self::Violet,
            }
        }
    }

    travelled = 0;
    current_pos = Waypoints::Red;
    for &instruction in program
        .iter()
        .sorted_by_key(|&x| LongestDistanceWaypoints::from(x))
    {
        travelled += move_robot(current_pos, instruction);
        current_pos = instruction;
    }

    println!("Day 2 Part 2: {travelled}");

    Ok(())
}
