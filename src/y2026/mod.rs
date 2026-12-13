mod d01;
mod d02;
mod d03;
mod d04;
mod d05;

pub static LOOKUP: [(fn(&str) -> i64, fn(&str) -> i64); 5] = [
    (d01::p1, d01::p2),
    (d02::p1, d02::p2),
    (d03::p1, d03::p2),
    (d04::p1, d04::p2),
    (d05::p1, d05::p2),
];
