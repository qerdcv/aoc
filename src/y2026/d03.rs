pub fn p1(input: &str) -> i64 {
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let (rows, cols) = (grid.len(), grid[0].len());
    let mut result = 0;

    for r in 0..rows - 1 {
        for c in 0..cols - 1 {
            let steps = usize::min(rows - r, cols - c);
            if steps == 0 {
                continue;
            }

            for step in 1..steps {
                if grid[r][c] == b'#'
                    && grid[r + step][c] == b'#'
                    && grid[r][c + step] == b'#'
                    && grid[r + step][c + step] == b'#'
                {
                    result += 1;
                }
            }
        }
    }

    result
}

pub fn p2(input: &str) -> i64 {
    let grid: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let hashes: Vec<(i64, i64)> = grid
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            let a = row
                .iter()
                .enumerate()
                .filter(|(_, b)| **b == b'#')
                .map(move |(j, _)| (i as i64, j as i64))
                .collect::<Vec<(i64, i64)>>();
            a
        })
        .collect();
    let (rows, cols) = (grid.len(), grid[0].len());
    let outbounds =
        |p: (i64, i64)| (p.0 < 0 || p.0 >= rows as i64) || (p.1 < 0 || p.1 >= cols as i64);

    let mut result = 0;

    for (i, a) in hashes.iter().enumerate() {
        for b in &hashes[i + 1..] {
            if b.1 <= a.1 {
                continue;
            }
            let c = (a.0 - a.1 + b.1, a.0 + a.1 - b.0);
            let d = (b.1 + b.0 - a.1, b.1 - b.0 + a.0);
            if !outbounds(c)
                && !outbounds(d)
                && grid[c.0 as usize][c.1 as usize] == b'#'
                && grid[d.0 as usize][d.1 as usize] == b'#'
            {
                result += 1;
            }
        }
    }

    result
}
