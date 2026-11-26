use beaver_game::core::card::{Card, Color};

fn main() {
    let mut carta = Card::new(Color::Black);

    carta.print_color();
    carta.reveal();
    carta.print_color();
}
