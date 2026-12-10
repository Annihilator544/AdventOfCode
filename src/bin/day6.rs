use std::collections::HashMap;
use std::collections::VecDeque;
use std::env;
use std::fs;

use regex::Regex;

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day6.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut edges: Vec<Vec<i32>> = Vec::new();
    let mut edgeindexmap: HashMap<i32, usize> = HashMap::new();
    let mut idx = 0;
    for content in contents.lines() {
        let re = Regex::new(r"(\d+)-(\S*)").unwrap();
        let s = content.trim();
        let caps = re.captures(&s).unwrap();
        let mut edge: Vec<i32> = Vec::new();
        edge.push(caps[1].parse::<i32>().unwrap());
        caps[2]
            .split(',')
            .for_each(|f| edge.push(f.parse::<i32>().unwrap()));
        for x in edge.iter().copied() {
            if !edgeindexmap.contains_key(&x) {
                edgeindexmap.insert(x, idx);
                idx += 1;
            }
        }
        edges.push(edge);
    }

    let mut adjmatrix: Vec<Vec<i32>> = vec![vec![0; edgeindexmap.len()]; edgeindexmap.len()];

    for edge in edges {
        let source = *edgeindexmap.get(&edge[0]).unwrap();
        for i in 1..edge.len() {
            let target = *edgeindexmap.get(&edge[i]).unwrap();
            adjmatrix[source][target] = 1;
            adjmatrix[target][source] = 1;
        }
    }
    let ecc = eccentricities(adjmatrix);
    let radius = ecc.iter().flatten().copied().min();
    let mut center = 0;
    for n in 0..ecc.len() {
        if ecc[n] == radius {
            center = n;
        }
    }

    for (key, value) in edgeindexmap {
        if value == center {
            println!("Center {}", key);
        }
    }

}

fn eccentricities(adj: Vec<Vec<i32>>) -> Vec<Option<usize>> {
    let n = adj.len();
    let mut result = Vec::with_capacity(n);
    for start in 0..n {
        let mut dist = vec![usize::MAX; n];
        let mut queue = VecDeque::new();
        dist[start] = 0;
        queue.push_back(start);

        while let Some(u) = queue.pop_front() {
            for (v, &connected) in adj[u].iter().enumerate() {
                if connected == 1 && dist[v] == usize::MAX {
                    dist[v] = dist[u] + 1;
                    queue.push_back(v);
                }
            }
        }

        if dist.iter().any(|&d| d == usize::MAX) {
            result.push(None);
        } else {
            result.push(Some(*dist.iter().max().unwrap()));
        }
    }
    result
}
