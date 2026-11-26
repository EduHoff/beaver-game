use crate::core::card::Card;

pub enum PlayerState {
    ELIGIBLE,
    STOPPED,
    COLLAPSED,
}

struct Player {
    hand: Vec<Card>,
    state: PlayerState,
}
