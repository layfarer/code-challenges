use std::collections::VecDeque;

const WHITE: u8 = 0;
const BLACK: u8 = 1;

impl Solution {
    pub fn possible_bipartition(n: i32, dislikes: Vec<Vec<i32>>) -> bool {
        let n = n as usize;
        let mut adj = vec![Vec::new(); n];
        for dis in dislikes {
            let (u, v) = (dis[0] as usize - 1, dis[1] as usize - 1);
            adj[u].push(v);
            adj[v].push(u);
        }

        let mut color = vec![None; n];
        for start in 0..n {
            if color[start].is_some() {
                continue;
            }
            color[start] = Some(WHITE);
            let mut q = VecDeque::from([(start, WHITE)]);

            while let Some((u, cu)) = q.pop_front() {
                let other = 1 - cu;
                for &v in &adj[u] {
                    match color[v] {
                        None => {
                            color[v] = Some(other);
                            q.push_back((v, other));
                        }
                        Some(cv) if cv == cu => return false,
                        Some(_) => {}
                    }
                }
            }
        }
        true
    }
}

