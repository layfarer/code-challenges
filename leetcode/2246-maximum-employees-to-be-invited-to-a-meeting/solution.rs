impl Solution {
    pub fn maximum_invitations(favorite: Vec<i32>) -> i32 {
        let n = favorite.len();
        let mut indeg = vec![0; n];
        for &v in &favorite {
            indeg[v as usize] += 1;
        }

        let mut depth = vec![0; n];
        let mut ready: Vec<usize> = (0..n).filter(|&u| indeg[u] == 0).collect();
        while let Some(u) = ready.pop() {
            let v = favorite[u] as usize;
            depth[v] = depth[v].max(depth[u] + 1);
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.push(v);
            }
        }
        
        fn take_cycle(start: usize, favorite: &[i32], indeg: &mut [u32]) -> usize {
            let mut u = start;
            let mut len = 0;
            while indeg[u] > 0 {
                indeg[u] = 0;
                len += 1;
                u = favorite[u] as usize;
            }
            len
        }

        let mut longest_cycle = 0;
        let mut pairs_total = 0;
        for u in 0..n {
            match take_cycle(u, &favorite, &mut indeg) {
                0 => {},
                2 => {
                    let v = favorite[u] as usize;
                    pairs_total += 2 + depth[u] + depth[v];
                }
                len => longest_cycle = longest_cycle.max(len),
            }
        }

        longest_cycle.max(pairs_total) as i32
    }
}
