use std::collections::VecDeque;
use std::io;

// UDLR
const MOVES: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn step(r: usize, c: usize, (dr, dc): (isize, isize)) -> (usize, usize) {
    (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc))
}

fn main() {
    let input = io::read_to_string(io::stdin()).unwrap();
    let mut it = input.split_ascii_whitespace();
    let rows: usize = it.next().unwrap().parse().unwrap();
    let cols: usize = it.next().unwrap().parse().unwrap();

    let mut grid: Vec<Vec<char>> = it.take(rows).map(|s| s.chars().collect()).collect();

    let (mut sr, mut sc) = (0, 0);
    let mut caught = false;

    for r in 0..rows {
        for c in 0..cols {
            match grid[r][c] {
                'S' => (sr, sc) = (r, c),
                'C' => {
                    for dir in MOVES {
                        let (mut nr, mut nc) = step(r, c, dir);
                        while grid[nr][nc] != 'W' {
                            match grid[nr][nc] {
                                'S' => caught = true,
                                '.' => grid[nr][nc] = 'c',
                                _ => {}
                            }
                            (nr, nc) = step(nr, nc, dir);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let mut dist = vec![vec![None; cols]; rows];
    let mut used = vec![vec![false; cols]; rows];
    let mut q = VecDeque::new();
    if !caught {
        dist[sr][sc] = Some(0);
        q.push_back((sr, sc, 0));
    }

    while let Some((r, c, d)) = q.pop_front() {
        for dir in MOVES {
            let (mut nr, mut nc) = step(r, c, dir);
            while let Some(i) = "UDLR".find(grid[nr][nc]) {
                if used[nr][nc] {
                    break;
                }
                used[nr][nc] = true;
                (nr, nc) = step(nr, nc, MOVES[i]);
            }
            if grid[nr][nc] == '.' && dist[nr][nc].is_none() {
                dist[nr][nc] = Some(d + 1);
                q.push_back((nr, nc, d + 1));
            }
        }
    }

    for r in 0..rows {
        for c in 0..cols {
            if matches!(grid[r][c], '.' | 'c') {
                match dist[r][c] {
                    Some(d) => println!("{d}"),
                    None => println!("-1"),
                }
            }
        }
    }
}
