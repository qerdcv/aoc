fn fits_period(code: &[u8], p: usize) -> bool {
    let mut seen = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        let slot = &mut seen[i % p];
        if *slot == b'?' {
            *slot = c;
        } else if *slot != c {
            return false;
        }
    }
    true
}

fn min_instructions(code: &[u8]) -> usize {
    (1..=code.len())
        .find(|&p| fits_period(code, p))
        .unwrap_or(1)
}

pub fn p1(input: &str) -> i64 {
    input
        .lines()
        .map(|l| min_instructions(l.as_bytes()) as i64)
        .sum()
}

pub fn p2(input: &str) -> i64 {
    min_instructions(
    input.replace("\n", "").as_bytes() 
    ) as i64
}
