use std::collections::VecDeque;

use crate::core::card::Card;

pub enum PlayerState {
    ELIGIBLE,
    STOPPED,
    COLLAPSED,
}

pub struct Player {
    state: PlayerState,
    secret_hand: Vec<Card>,
    public_sequence: VecDeque<Card>,
}

impl Default for Player {
    fn default() -> Self {
        Player::new()
    }
}

impl Player {
    pub const fn new() -> Player {
        Player {
            state: PlayerState::ELIGIBLE,
            secret_hand: Vec::new(),
            public_sequence: VecDeque::new(),
        }
    }

    pub fn draw(&mut self, cards: Vec<Card>) {
        for c in cards {
            self.secret_hand.push(c);
        }
    }

    pub fn discard(&mut self, index: usize) -> Option<Card> {
        if index < self.secret_hand.len() {
            Some(self.secret_hand.remove(index))
        } else {
            None
        }
    }
}
