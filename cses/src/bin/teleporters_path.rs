use std::io::{self, Read};

fn solve() -> Option<Vec<usize>> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input
        .split_ascii_whitespace()
        .map(|x| x.parse::<usize>().unwrap());

    let n = it.next().unwrap();
    let m = it.next().unwrap();

    let mut adj = vec![Vec::new(); n + 1];
    for _ in 0..m {
        let u = it.next().unwrap();
        let v = it.next().unwrap();
        adj[u].push(v);
    }

    let mut in_deg = vec![0; n + 1];
    let out_deg: Vec<usize> = adj.iter().map(Vec::len).collect();
    for &v in adj.iter().flatten() {
        in_deg[v] += 1;
    }

    let in_equal_out = in_deg[2..n]
        .iter()
        .zip(out_deg[2..n].iter())
        .all(|(a, b)| a == b);

    let start_end_ok = out_deg[1] == in_deg[1] + 1 && in_deg[n] == out_deg[n] + 1;

    if !in_equal_out || !start_end_ok {
        return None;
    }

    hierholzer_directed(adj, m)
}

fn hierholzer_directed(mut adj: Vec<Vec<usize>>, m: usize) -> Option<Vec<usize>> {
    fn dfs(v: usize, adj: &mut [Vec<usize>], path: &mut Vec<usize>) {
        while let Some(u) = adj[v].pop() {
            dfs(u, adj, path);
        }
        path.push(v);
    }

    let mut path = Vec::with_capacity(m + 1);
    dfs(1, &mut adj, &mut path);

    if path.len() != m + 1 {
        return None;
    }

    path.reverse();
    Some(path)
}

fn main() {
    match solve() {
        None => println!("IMPOSSIBLE"),
        Some(path) => {
            let out = path
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            println!("{out}");
        }
    }
}
