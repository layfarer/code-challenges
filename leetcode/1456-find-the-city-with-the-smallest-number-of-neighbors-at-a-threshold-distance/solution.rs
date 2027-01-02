impl Solution {
    pub fn find_the_city(n: i32, edges: Vec<Vec<i32>>, distance_threshold: i32) -> i32 {
        let n = n as usize;
        let mut dist = vec![vec![u32::MAX as u64; n]; n];
        for e in edges {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2] as u64);
            dist[u][v] = w;
            dist[v][u] = w;
        }

        for i in 0..n {
            dist[i][i] = 0;
        }

        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    if dist[i][k] + dist[k][j] < dist[i][j] {
                        dist[i][j] = dist[i][k] + dist[k][j];
                    }
                }
            }
        }

        let mut ret = -1;
        let mut min_neighbor = usize::MAX;
        let limit = distance_threshold as u64;
        
    (0..n)
        .rev()
        .min_by_key(|&u| dist[u].iter().filter(|&&w| w <= limit).count())
        .unwrap() as i32
    }
}
