use std::collections::VecDeque;
use std::io;

fn main() -> io::Result<()> {
    let input = io::read_to_string(io::stdin())?;
    let mut it = input
        .split_whitespace()
        .map(|x| x.parse::<usize>().unwrap());

    let n = it.next().unwrap();
    let adj: Vec<Vec<usize>> = (0..n)
        .map(|_| {
            let m = it.next().unwrap();
            it.by_ref().take(m).map(|v| v - 1).collect()
        })
        .collect();

    let mut dist = vec![None; n];
    dist[0] = Some(1);
    let mut q = VecDeque::from([(0, 1)]);
    let mut visited = 1;
    let mut shortest = None;

    while let Some((u, d)) = q.pop_front() {
        if adj[u].is_empty() && shortest.is_none() {
            shortest = Some(d);
        }
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(d + 1);
                visited += 1;
                q.push_back((v, d + 1));
            }
        }
    }

    println!("{}", if visited == n { "Y" } else { "N" });
    println!("{}", shortest.unwrap());
    Ok(())
}
