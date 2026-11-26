use std::collections::VecDeque;

use crate::core::card::Card;

pub enum PlayerState {
    ELIGIBLE,
    STOPPED,
    COLLAPSED,
}

struct Player {
    state: PlayerState,
    secret_hand: Vec<Card>,
    public_sequence: VecDeque<Card>,
}

impl Player {
    pub const fn new() -> Player {
        Player {
            state: PlayerState::ELIGIBLE,
            secret_hand: Vec::new(),
            public_sequence: VecDeque::new(),
        }
    }
}
