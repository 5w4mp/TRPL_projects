use std::cmp::Ordering;
use std::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Color {
    pub const fn sort_rank(self) -> u8 {
        match self {
            Self::Red => 0,
            Self::Violet => 1,
            Self::Blue => 2,
            Self::Green => 3,
            Self::Yellow => 4,
            Self::Orange => 5,
        }
    }
    pub fn sort_by_best_order(input: &mut [Color]) {
        input.sort_by_key(|color| color.sort_rank());
    }
    pub fn parser(file: &str) -> Vec<Color> {
        file.chars().filter_map(Self::from_char).collect()
    }
    pub fn load_program(file: &str) -> Result<Vec<Color>, Box<dyn Error>>  {
        let content = std::fs::read_to_string(file)?;
        Ok(Self::parser(&content))
    }
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }
    pub fn distance_to(self, target: Self) -> u64 {
        let cur = self as u64;
        let next = target as u64;

        match next.cmp(&cur) {
            Ordering::Greater => next - cur,   // target is ahead in the same cyvle
            Ordering::Less =>(6 - cur) + next,// Wrap around the end of the cycle
            Ordering::Equal => 6             // Wrap around to the next match
        }
    }
    pub fn total_distance(program: &[Color]) -> u64 {
        let mut cur = Color::Red;
        let mut distance = 0;

        for &target in program {
            distance += cur.distance_to(target);
            cur = target;
        }
        distance
    }
}