use std::collections::VecDeque;

impl Solution {
    pub fn is_bipartite(graph: Vec<Vec<i32>>) -> bool {
        let n = graph.len();
        let mut color = vec![None; n];
        for s in 0..n {
            if color[s].is_none() {
                color[s] = Some(0);
                let mut q = VecDeque::from([s]);
                while let Some(u) = q.pop_front() {
                    for v in &graph[u] {
                        let v = *v as usize;
                        if color[v].is_none() {
                            color[v] = Some(1 - color[u].unwrap());
                            q.push_back(v);
                        } else if color[v] == color[u] {
                            return false;
                        }
                    }
                }
            }
        }

        true
    }
}
