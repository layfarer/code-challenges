use std::collections::{HashSet, VecDeque};

type State = Vec<Vec<i32>>;

const ROWS: usize = 2;
const COLS: usize = 3;

impl Solution {
    pub fn sliding_puzzle(board: State) -> i32 {
        let target = vec![vec![1, 2, 3], vec![4, 5, 0]];
        let mut visited = HashSet::new();
        visited.insert(board.clone());
        let mut q = VecDeque::from([(board, 0)]);
        while let Some((now, d)) = q.pop_front() {
            if now == target {
                return d;
            }
            let blank = Self::get_blank(&now);
            for nxt in Self::neighbors(blank, &now, &mut visited) {
                q.push_back((nxt, d + 1));
            }
        }
        -1
    }

    fn neighbors(blank: (usize, usize), board: &State, visited: &mut HashSet<State>) -> Vec<State> {
        let mut states = Vec::with_capacity(3);
        let (r, c) = blank;
        for (dr, dc) in [(0, 1), (-1, 0), (1, 0), (0, -1)] {
            let (nr, nc) = (r as i32 + dr, c as i32 + dc);
            if nr < 0 || nc < 0 || nr >= ROWS as i32 || nc >= COLS as i32 {
                continue;
            }
            let (ur, uc) = (nr as usize, nc as usize);
            let mut new = board.clone();
            new[r][c] = board[ur][uc];
            new[ur][uc] = board[r][c];
            if visited.insert(new.clone()) {
                states.push(new);
            }
        }
        states
    }

    fn get_blank(board: &State) -> (usize, usize) {
        for r in 0..ROWS {
            for c in 0..COLS {
                if board[r][c] == 0 {
                    return (r, c);
                }
            }
        }
        unreachable!()
    }
}

