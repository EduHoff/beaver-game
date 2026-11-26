use beaver_game::core::card::{Card, Color};

fn main() {
    let carta = Card::new(Color::Black);

    carta.print_color();
}
