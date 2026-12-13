use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
enum Op {
    Add(i64),
    Div(i64),
    Mul(i64),
    Replace(i64, i64),
    Oct,
    Del,
}

fn product<T: Copy>(items: &[T], size: usize) -> impl Iterator<Item = Vec<T>> {
    let mut idx = vec![0usize; size];
    let mut done = items.is_empty() && size > 0;

    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let current = idx.iter().map(|&i| items[i]).collect();

        let mut pos = idx.len();
        loop {
            if pos == 0 {
                done = true;
                break;
            }
            pos -= 1;
            idx[pos] += 1;
            if idx[pos] < items.len() {
                break;
            }
            idx[pos] = 0;
        }
        Some(current)
    })
}

fn eval(ops: &[Op]) -> i64 {
    let mut result = 0;
    for &op in ops {
        result = apply(result, op);
    }
    result
}

fn apply(v: i64, op: Op) -> i64 {
    let s = v.to_string();
    let next = match op {
        Op::Add(c) if v == 0 => c,
        Op::Add(c) => format!("{s}{c}").parse().unwrap(),
        Op::Div(c) => v / c,
        Op::Mul(c) => v * c,
        Op::Replace(a, b) => s.replace(&a.to_string(), &b.to_string()).parse().unwrap(),
        Op::Oct => format!("{v:o}").parse().unwrap(),
        Op::Del => v / 10,
    };
    if next > 9999 { v } else { next }
}

fn parse(input: &str) -> Vec<Op> {
    input
        .split(" ")
        .map(|i| i.strip_circumfix("[", "]").unwrap())
        .map(|i| {
            if let Ok(i) = i.parse::<i64>() {
                Op::Add(i)
            } else if i.starts_with("/") {
                Op::Div(i[1..].parse().unwrap())
            } else if i.starts_with("*") {
                Op::Mul(i[1..].parse().unwrap())
            } else if i.contains("->") {
                let (a, b) = i.split_once("->").unwrap();
                Op::Replace(a.parse().unwrap(), b.parse().unwrap())
            } else if i == "oct" {
                Op::Oct
            } else if i == "bksp" {
                Op::Del
            } else {
                unreachable!()
            }
        })
        .collect::<Vec<Op>>()
}

pub fn p1(input: &str) -> i64 {
    let ops = parse(input);
    let mut seen = HashSet::new();
    (1..=3)
        .flat_map(|i| product(&ops, i))
        .into_iter()
        .map(|ops| eval(&ops))
        .filter(|&n| seen.insert(n))
        .sum()
}


pub fn p2(input: &str) -> i64 {
    let ops = parse(input);
    let mut seen = HashSet::new();
    let mut queue = vec![0];
    while let Some(v) = queue.pop() {
        for &op in &ops {
            let next = apply(v, op);
            if seen.insert(next) {
                queue.push(next);
            }
        }
    }
    seen.iter().sum()
}

