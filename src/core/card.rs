use core::fmt;

pub enum Color {
    Black,
    Red,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Color::Black => write!(f, "Black"),
            Color::Red => write!(f, "Red"),
        }
    }
}

pub struct Card {
    color: Color,
}

impl Card {
    pub const fn new(color: Color) -> Card {
        Card { color }
    }

    pub fn print_color(&self) {
        println!("{}", self.color);
    }
}
