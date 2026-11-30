use core::fmt;

#[derive(PartialEq, Clone, Copy)]
pub enum Color {
    Black,
    Red,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Visibility {
    Hidden,
    Revealed,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Color::Black => write!(f, "Black"),
            Color::Red => write!(f, "Red"),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Card {
    color: Color,
    visibility: Visibility,
}

impl Card {
    pub const fn new(color: Color) -> Card {
        Card {
            color,
            visibility: Visibility::Hidden,
        }
    }

    pub const fn reveal(&mut self) {
        self.visibility = Visibility::Revealed;
    }

    pub const fn hide(&mut self) {
        self.visibility = Visibility::Hidden;
    }

    pub const fn color(&self) -> &Color {
        &self.color
    }

    pub fn print_color(&self) {
        match self.visibility {
            Visibility::Hidden => println!("?"),
            Visibility::Revealed => println!("{}", self.color),
        }
    }
}
