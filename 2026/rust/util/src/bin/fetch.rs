//! Downloads a day's input unless it is already cached. A binary of `util` so
//! that it works even while a solution does not compile.

fn main() {
    let day = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse().ok())
        .expect("Usage: fetch DAY");

    util::read_input(util::YEAR, day);
}
