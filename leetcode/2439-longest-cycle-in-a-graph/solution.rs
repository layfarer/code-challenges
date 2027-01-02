use std::collections::VecDeque;

impl Solution {
    pub fn longest_cycle(edges: Vec<i32>) -> i32 {
        let n = edges.len();
        let mut indeg = vec![0; n];
        for &e in &edges {
            if let Ok(v) = usize::try_from(e) {
                indeg[v] += 1;
            }
        }

        let mut ready: VecDeque<usize> = (0..n).filter(|&u| indeg[u] == 0).collect();
        while let Some(u) = ready.pop_front() {
            let Ok(v) = usize::try_from(edges[u]) else { continue };
            indeg[v] -= 1;
            if indeg[v] == 0 {
                ready.push_back(v);
            }
        }

        let mut longest = -1;
        for u in 0..n {
            if indeg[u] == 0 {
                continue;
            }
            let mut u = u;
            let mut len = 0;
            while indeg[u] > 0 {
                indeg[u] = 0;
                len += 1;
                u = edges[u] as usize;
            }
            longest = longest.max(len);
        }
        if longest == 0 {
            -1
        } else {
            longest
        }
    }
}
