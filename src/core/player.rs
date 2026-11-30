use std::collections::VecDeque;

use crate::core::card::{Card, Color};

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

    pub fn draw(&mut self, card: Card) {
        self.secret_hand.push(card);
    }

    pub fn discard(&mut self, index: usize) -> Option<Card> {
        if index < self.secret_hand.len() {
            Some(self.secret_hand.remove(index))
        } else {
            None
        }
    }

    pub fn has_red_card(&self) -> bool {
        if self.secret_hand.is_empty() {
            return false;
        }

        for c in &self.secret_hand {
            if *c.color() == Color::Red {
                return true;
            }
        }

        false
    }

    pub const fn has_cards(&self) -> bool {
        !self.secret_hand.is_empty()
    }

    pub const fn total_secret_hand(&self) -> usize {
        self.secret_hand.len()
    }

    pub fn total_public_sequence(&self) -> usize {
        self.public_sequence.len()
    }
}
