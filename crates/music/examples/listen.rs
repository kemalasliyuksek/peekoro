//! Prints what the players say, at the start and after every change.

use peekoro_music::Players;

fn main() {
    let (players, signals) = Players::connect().expect("a session bus");
    println!("{:#?}", players.read());
    for () in signals {
        println!("{:#?}", players.read());
    }
}
