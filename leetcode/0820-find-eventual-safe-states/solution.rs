impl Solution {
    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        let n = graph.len();
        let mut color = vec![0; n];

        fn dfs(u: usize, graph: &[Vec<i32>], color: &mut [u8]) -> bool {
            if color[u] != 0 {
                return color[u] == 2;
            }
            color[u] = 1;
            for &v in &graph[u] {
                if !dfs(v as usize, graph, color) {
                    return false;
                }
            }
            color[u] = 2;
            true
        }

        (0..n)
        .filter(|&u| dfs(u, &graph, &mut color))
        .map(|u| u as i32)
        .collect()
    }
}
