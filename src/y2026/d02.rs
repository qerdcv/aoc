const PATH: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];
const N: usize = 6;

pub fn p1(input: &str) -> i64 {
    let mut ptr = 0usize;
    for &b in input.as_bytes() {
        ptr += 1;
        while PATH[ptr % N] != b {
            ptr += 1;
        }
    }

    ptr as i64
}

fn index_of(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

pub fn p2(input: &str) -> i64 {
    let mut counter = [0usize; N];
    for &b in input.as_bytes() {
        counter[index_of(b)] += 1;
    }

    let mut pos = 0;
    let mut result = 0;
    for k in 0..N {
        let idx = (N - k) % N;
        if counter[idx] == 0 {
            continue;
        }

        let back = (pos + N - idx) % N;
        result += (N - back) + (counter[idx] - 1) * N;
        pos = idx;
    }

    result as i64
}
