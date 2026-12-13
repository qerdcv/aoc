mod d01;
mod d02;
mod d03;
mod d04;
mod d05;
mod d06;
mod d07;
mod d08;

pub static LOOKUP: [(fn(&str) -> i64, fn(&str) -> i64); 8] = [
    (d01::p1, d01::p2),
    (d02::p1, d02::p2),
    (d03::p1, d03::p2),
    (d04::p1, d04::p2),
    (d05::p1, d05::p2),
    (d06::p1, d06::p2),
    (d07::p1, d07::p2),
    (d08::p1, d08::p2),
];
