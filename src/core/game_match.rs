use rand::seq::SliceRandom;

use crate::core::{
    card::{Card, Color},
    player::Player,
};

pub struct Game {
    players: Vec<Player>,
    draw_pile: Vec<Card>,
    discard_pile: Vec<Card>,
}

impl Game {
    pub fn start_game() {}

    fn generate_cards(&self) -> Vec<Card> {
        let total_cards = self.players.len().div_ceil(6) * 52;
        let mut deck: Vec<Card> = vec![];

        for _ in 0..(total_cards / 2) {
            let c = Card::new(Color::Black);
            deck.push(c);
        }

        for _ in 0..(total_cards / 2) {
            let c = Card::new(Color::Red);
            deck.push(c);
        }

        let mut rng = rand::rng();
        deck.shuffle(&mut rng);
        deck
    }
}
