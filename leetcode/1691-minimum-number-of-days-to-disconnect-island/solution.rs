impl Solution {
    pub fn min_days(grid: Vec<Vec<i32>>) -> i32 {
        let rows = grid.len();
        let cols = grid[0].len();
        let mut graph = vec![Vec::new(); rows * cols];

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] == 1 {
                    let cur = Self::node_of(r, c, cols);
                    for (dr, dc) in [(0, 1), (1, 0)] {
                        let (nr, nc) = (r + dr, c + dc);
                        if nr >= rows || nc >= cols || grid[nr][nc] != 1 {
                            continue;
                        }
                        let next = Self::node_of(nr, nc, cols);
                        graph[cur].push(next);
                        graph[next].push(cur);
                    }
                }
            }
        }

        let mut disc = vec![u32::MAX; rows * cols];
        let mut low = vec![u32::MAX; rows * cols];
        let mut has_cut = false;
        let mut islands = 0;
        let mut land = 0;

        for r in 0..rows {
            for c in 0..cols {
                if grid[r][c] != 1 {
                    continue;
                }
                land += 1;
                let u = Self::node_of(r, c, cols);
                if disc[u] == u32::MAX {
                    islands += 1;
                    Self::dfs(u, usize::MAX, 0, &graph, &mut disc, &mut low, &mut has_cut);
                }
            }
        }

        match (islands, land, has_cut) {
            (1, 1, _) | (1, _, true) => 1,
            (1, _, false) => 2,
            _ => 0
        }
    }

    fn node_of(r: usize, c: usize, n: usize) -> usize {
        n * r + c
    }

    fn dfs(
        u: usize,
        parent: usize,
        time: u32,
        graph: &[Vec<usize>],
        disc: &mut [u32],
        low: &mut [u32],
        has_cut: &mut bool,
    ) {
        disc[u] = time;
        low[u] = time;
        let mut children = 0;
        for &v in &graph[u] {
            if disc[v] == u32::MAX {
                children += 1;
                Self::dfs(v, u, time + 1, graph, disc, low, has_cut);
                low[u] = low[u].min(low[v]);
                if parent != usize::MAX && low[v] >= disc[u] {
                    *has_cut = true;
                }
            } else if v != parent {
                low[u] = low[u].min(disc[v]);
            }
        }

        if parent == usize::MAX && children >= 2 {
            *has_cut = true;
        }
    }
}

