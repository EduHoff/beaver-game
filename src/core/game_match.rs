use crate::core::{card::Card, player::Player};

pub struct Game {
    players: Vec<Player>,
    draw_pile: Vec<Card>,
    discard_pile: Vec<Card>,
}
