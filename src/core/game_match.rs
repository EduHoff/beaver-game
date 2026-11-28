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

#[cfg(test)]
mod tests {
    use super::*;

    fn game_with_players(n: usize) -> Game {
        let players = (0..n).map(|_| Player::new()).collect();
        Game {
            players,
            draw_pile: Vec::new(),
            discard_pile: Vec::new(),
        }
    }

    #[test]
    fn generates_52_cards_for_up_to_6_players() {
        for n in 1..=6 {
            let game = game_with_players(n);
            let deck = game.generate_cards();
            assert_eq!(deck.len(), 52, "failed with {n} players");
        }
    }

    #[test]
    fn generates_104_cards_for_7_to_12_players() {
        for n in 7..=12 {
            let game = game_with_players(n);
            let deck = game.generate_cards();
            assert_eq!(deck.len(), 104, "failed with {n} players");
        }
    }

    #[test]
    fn keeps_proportion_1_to_1() {
        let game = game_with_players(6);
        let deck = game.generate_cards();

        let black = deck.iter().filter(|c| *c.color() == Color::Black).count();
        let red = deck.iter().filter(|c| *c.color() == Color::Red).count();

        assert_eq!(black, red);
        assert_eq!(black + red, deck.len());
    }
}
