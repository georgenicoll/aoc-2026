use parse_display::{Display, FromStr};

#[derive(Display, FromStr, Debug)]
pub enum Direction {
    #[display("L")]
    Left,
    #[display("R")]
    Right,
}

#[derive(Display, FromStr, Debug)]
#[display("{direction}{distance}")]
#[from_str(regex = r"(?P<direction>[LR])(?P<distance>\d+)")]
pub struct Rotation {
    direction: Direction,
    distance: i32,
}


const MOD: i32 = 100;

pub fn day_1_part1(rotations: &Vec<Rotation>) -> u32 {
    let mut current = 50;
    let mut zero_hits = 0;

    for r in rotations {
        //apply the rotation
        let next = match r.direction {
            Direction::Left => (current - r.distance).rem_euclid(MOD),
            Direction::Right => (current + r.distance).rem_euclid(MOD),
        };
        if next == 0 {
            zero_hits += 1;
        }
        current = next;
    }

    zero_hits
}

pub fn day_1_part2(rotations: &Vec<Rotation>) -> u32 {
    let mut current = 50;
    let mut zero_hits = 0;

    for r in rotations {
        //apply the rotation
        let increment: i32 = match r.direction {
            Direction::Left => -1,
            Direction::Right => 1,
        };
        for _ in 0..r.distance {
            current = (current + increment).rem_euclid(MOD);
            if current == 0 {
                zero_hits += 1;
            }
        }
    }

    zero_hits
}