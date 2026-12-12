use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

fn counter(input: &str) -> HashMap<i64, i64> {
    let mut counter = HashMap::<i64, i64>::new();
    for n in input.lines().map(|n| n.parse().unwrap()) {
        *counter.entry(n).or_default() += 1;
    }

    counter
}

pub fn p1(input: &str) -> i64 {
    let cntr = counter(input);
    let mut nums = BinaryHeap::with_capacity(4);
    for (n, cnt) in cntr {
        nums.push(Reverse((cnt, n)));
        if nums.len() > 3 {
            nums.pop();
        }
    }

    nums.into_sorted_vec()
        .into_iter()
        .map(|Reverse((_, n))| n)
        .product()
}

pub fn p2(input: &str) -> i64 {
    let cntr = counter(input);
    let mut nums = BinaryHeap::with_capacity(4);
    for (n, cnt) in cntr {
        nums.push((cnt, n));
        if nums.len() > 3 {
            nums.pop();
        }
    }

    nums.into_sorted_vec()
        .into_iter()
        .map(|(_, n)| n)
        .product()
}
