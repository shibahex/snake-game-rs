use std::{thread::sleep, time::Duration};

use snake_game::snake::matrix::Matrix;

fn main() {
    let m = Matrix::new();

    println!("{}", m);
    sleep(Duration::from_secs(3));
    print!("\x1B[2J\x1B[1;1H");
    println!("Hello, world!");
}
