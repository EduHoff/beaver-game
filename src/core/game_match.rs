use rand::{rngs::ThreadRng, seq::SliceRandom};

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
    #[must_use]
    pub fn start(total_players: usize) -> Game {
        let mut rng = rand::rng();
        let mut game = Game::new(total_players);
        let mut deck = game.generate_cards(&mut rng);

        for p in &mut game.players {
            for _ in 0..6 {
                let card = deck.pop().expect("deck ran out during mulligan");
                p.draw(card);
            }
            Game::mulligan(p, &mut deck, &mut rng);
        }

        for c in deck {
            game.draw_pile.push(c);
        }

        game
    }

    fn new(total_players: usize) -> Game {
        let players = (0..total_players).map(|_| Player::new()).collect();
        Game {
            players,
            draw_pile: Vec::new(),
            discard_pile: Vec::new(),
        }
    }

    fn generate_cards(&self, rng: &mut ThreadRng) -> Vec<Card> {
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

        deck.shuffle(rng);
        deck
    }

    fn mulligan(player: &mut Player, deck: &mut Vec<Card>, rng: &mut ThreadRng) {
        loop {
            if player.has_red_card() {
                return;
            }

            while player.has_cards() {
                let card = player.discard(0).expect("deck ran out during mulligan");
                deck.push(card);
            }

            deck.shuffle(rng);

            for _ in 0..6 {
                let card = deck.pop().expect("deck ran out during mulligan");
                player.draw(card);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_52_cards_for_up_to_6_players() {
        for n in 1..=6 {
            let game = Game::new(n);
            let mut rng = rand::rng();
            let deck = game.generate_cards(&mut rng);
            assert_eq!(deck.len(), 52, "failed with {n} players");
        }
    }

    #[test]
    fn generates_104_cards_for_7_to_12_players() {
        for n in 7..=12 {
            let game = Game::new(n);
            let mut rng = rand::rng();
            let deck = game.generate_cards(&mut rng);
            assert_eq!(deck.len(), 104, "failed with {n} players");
        }
    }

    #[test]
    fn keeps_proportion_1_to_1() {
        let game = Game::new(6);
        let mut rng = rand::rng();
        let deck = game.generate_cards(&mut rng);

        let black = deck.iter().filter(|c| *c.color() == Color::Black).count();
        let red = deck.iter().filter(|c| *c.color() == Color::Red).count();

        assert_eq!(black, red);
        assert_eq!(black + red, deck.len());
    }
}
