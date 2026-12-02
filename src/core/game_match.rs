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
    #[must_use]
    pub fn start(total_players: usize) -> Game {
        let mut rng = rand::rng();
        let mut game = Game::new(total_players);
        let mut deck = game.generate_cards(&mut rng);

        for p in &mut game.players {
            for _ in 0..3 {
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

    fn generate_cards<R: rand::Rng>(&self, rng: &mut R) -> Vec<Card> {
        let total_cards = self.players.len().div_ceil(5) * 52;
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

    fn mulligan<R: rand::Rng>(player: &mut Player, deck: &mut Vec<Card>, rng: &mut R) {
        loop {
            if player.has_red_card() {
                return;
            }

            while player.has_cards() {
                let card = player.discard(0).expect("deck ran out during mulligan");
                deck.push(card);
            }

            deck.shuffle(rng);

            for _ in 0..3 {
                let card = deck.pop().expect("deck ran out during mulligan");
                player.draw(card);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;

    use super::*;

    #[test]
    fn generates_52_cards_for_up_to_5_players() {
        for n in 1..=5 {
            let game = Game::new(n);
            let mut rng = rand::rng();
            let deck = game.generate_cards(&mut rng);
            assert_eq!(deck.len(), 52, "failed with {n} players");
        }
    }

    #[test]
    fn generates_104_cards_for_6_to_10_players() {
        for n in 6..=10 {
            let game = Game::new(n);
            let mut rng = rand::rng();
            let deck = game.generate_cards(&mut rng);
            assert_eq!(deck.len(), 104, "failed with {n} players");
        }
    }

    #[test]
    fn generates_156_cards_for_11_to_15_players() {
        for n in 11..=15 {
            let game = Game::new(n);
            let mut rng = rand::rng();
            let deck = game.generate_cards(&mut rng);
            assert_eq!(deck.len(), 156, "failed with {n} players");
        }
    }

    #[test]
    fn deck_is_shuffled() {
        let game = Game::new(5);
        let mut rng = rand::rng();
        let a = game.generate_cards(&mut rng);
        let b = game.generate_cards(&mut rng);
        assert_ne!(a, b);
    }

    #[test]
    fn keeps_proportion_1_to_1() {
        let game = Game::new(5);
        let mut rng = rand::rng();
        let deck = game.generate_cards(&mut rng);

        let black = deck.iter().filter(|c| *c.color() == Color::Black).count();
        let red = deck.iter().filter(|c| *c.color() == Color::Red).count();

        assert_eq!(black, red);
        assert_eq!(black + red, deck.len());
    }

    #[test]
    fn mulligan_returns_immediately_if_hand_has_red() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(42);
        let mut player = Player::new();
        player.draw(Card::new(Color::Red));
        player.draw(Card::new(Color::Black));
        player.draw(Card::new(Color::Black));

        let mut deck = vec![Card::new(Color::Red); 10];

        Game::mulligan(&mut player, &mut deck, &mut rng);

        assert_eq!(player.total_secret_hand(), 3);
        assert!(player.has_red_card());
        assert_eq!(deck.len(), 10);
    }

    #[test]
    fn mulligan_redraws_until_red_appears() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let mut player = Player::new();

        player.draw(Card::new(Color::Black));
        player.draw(Card::new(Color::Black));
        player.draw(Card::new(Color::Black));

        let mut deck = vec![
            Card::new(Color::Black),
            Card::new(Color::Black),
            Card::new(Color::Black),
        ];
        deck.extend((0..20).map(|_| Card::new(Color::Red)));

        let cards_before = player.total_secret_hand() + deck.len();

        Game::mulligan(&mut player, &mut deck, &mut rng);

        assert!(player.has_red_card());
        assert_eq!(player.total_secret_hand(), 3);
        assert_eq!(player.total_secret_hand() + deck.len(), cards_before);
    }

    #[test]
    fn mulligan_can_loop_multiple_times() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(99);
        let mut player = Player::new();
        for _ in 0..3 {
            player.draw(Card::new(Color::Black));
        }
        let mut deck = Vec::new();
        for _ in 0..10 {
            deck.push(Card::new(Color::Black));
            deck.push(Card::new(Color::Black));
            deck.push(Card::new(Color::Black));
            deck.push(Card::new(Color::Red));
        }
        Game::mulligan(&mut player, &mut deck, &mut rng);
        assert!(player.has_red_card());
    }

    #[test]
    fn start_conserves_total_cards() {
        for n in 1..=10 {
            let game = Game::start(n);
            let in_hands: usize = game.players.iter().map(Player::total_secret_hand).sum();
            let total = in_hands + game.draw_pile.len() + game.discard_pile.len();
            assert_eq!(total, n.div_ceil(5) * 52, "with {n} players");
        }
    }
}
