impl Solution {
    pub fn critical_connections(n: i32, connections: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        fn dfs(
            u: usize,
            parent: usize,
            time: u32,
            graph: &[Vec<usize>],
            disc: &mut [u32],
            low: &mut [u32],
            bridges: &mut Vec<Vec<i32>>,
        ) {
            disc[u] = time;
            low[u] = time;
            for &v in &graph[u] {
                if disc[v] == u32::MAX {
                    dfs(v, u, time + 1, graph, disc, low, bridges);
                    low[u] = low[u].min(low[v]);
                    if low[v] > disc[u] {
                        bridges.push(vec![u as i32, v as i32]);
                    }
                } else if v != parent {
                    low[u] = low[u].min(disc[v]);
                }
            }
        }

        let n = n as usize;
        let mut graph = vec![Vec::new(); n];
        for conn in connections {
            let (u, v) = (conn[0] as usize, conn[1] as usize);
            graph[u].push(v);
            graph[v].push(u);
        }

        let mut disc = vec![u32::MAX; n];
        let mut low = vec![u32::MAX; n];
        let mut bridges = Vec::new();
        for u in 0..n {
            if disc[u] == u32::MAX {
                dfs(u, 0, 0, &graph, &mut disc, &mut low, &mut bridges);
            }
        }

        bridges
    }
}

