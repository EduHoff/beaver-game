#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Color {
    Black,
    Red,
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Visibility {
    Hidden,
    Revealed,
}

#[derive(Clone, Copy, PartialEq, Debug)]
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

    pub const fn visibility(&self) -> &Visibility {
        &self.visibility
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
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn new_card_is_hidden_with_given_color() {
        let card = Card::new(Color::Black);
        assert_eq!(card.color(), &Color::Black);

        let card = Card::new(Color::Red);
        assert_eq!(card.color(), &Color::Red);
    }

    #[test]
    fn new_card_is_hidden() {
        assert_eq!(Card::new(Color::Black).visibility(), &Visibility::Hidden);
    }

    #[test]
    fn reveal_sets_visibility_to_revealed() {
        let mut card = Card::new(Color::Black);
        card.reveal();
        assert_eq!(card.visibility(), &Visibility::Revealed);
    }

    #[test]
    fn hide_sets_visibility_back_to_hidden() {
        let mut card = Card::new(Color::Red);
        card.reveal();
        card.hide();
        assert_eq!(card.visibility(), &Visibility::Hidden);
    }
}
