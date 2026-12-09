use std::{env, fs};

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day3.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let forest: Vec<Vec<char>> = contents
        .lines()
        .map(|x| x.trim().chars().collect())
        .collect();

    let mut count = 0;

    let mut foresttrees: Vec<Vec<i32>> = Vec::new();

    let mut i = 0;
    for v in &forest {
        let mut j = 0;
        let mut pos: Vec<i32> = Vec::new();
        for char in v {
            if *char == '#' {
                pos.push(j);
                foresttrees.push(vec![i, j]);
            }
            j += 1;
        }
        let mut subsets: Vec<Vec<i32>> = Vec::new();
        backtrack(&mut subsets, &mut Vec::new(), &pos, 0);
        for s in subsets {
            if checksquare(&forest, &s, i) {
                count += 1;
            }
        }
        i += 1;
    }
    println!("Squares in forest {count}");

    let mut rotatedcount = 0;
    let n = forest.len() as i32;
    let inbounds =
        |r: i32, c: i32| r >= 0 && c >= 0 && r < n && c < forest[r as usize].len() as i32;

    for a in 0..foresttrees.len() {
        for b in a + 1..foresttrees.len() {
            let (r1, c1) = (foresttrees[a][0], foresttrees[a][1]);
            let (r2, c2) = (foresttrees[b][0], foresttrees[b][1]);
            if (r1 + r2 + c1 + c2) % 2 != 0 {
                continue;
            }
            let (sr, sc, dr, dc) = (r1 + r2, c1 + c2, r2 - r1, c2 - c1);
            let (r3, c3) = ((sr - dc) / 2, (sc + dr) / 2);
            let (r4, c4) = ((sr + dc) / 2, (sc - dr) / 2);
            if inbounds(r3, c3)
                && inbounds(r4, c4)
                && forest[r3 as usize][c3 as usize] == '#'
                && forest[r4 as usize][c4 as usize] == '#'
            {
                rotatedcount += 1;
            }
        }
    }
    rotatedcount /= 2;
    println!("Rotated squares in forest {rotatedcount}");
}

fn backtrack(subsets: &mut Vec<Vec<i32>>, subset: &mut Vec<i32>, pos: &[i32], start: usize) {
    if subset.len() == 2 {
        subsets.push(subset.clone());
        return;
    }
    for i in start..pos.len() {
        subset.push(pos[i]);
        backtrack(subsets, subset, pos, i + 1);
        subset.pop();
    }
}

fn checksquare(forest: &[Vec<char>], subset: &[i32], rowindex: i32) -> bool {
    let dist = subset[1] - subset[0];
    let checkrow = dist + rowindex;
    if checkrow + 1 > forest.len() as i32 {
        return false;
    }
    if forest[checkrow as usize][subset[0] as usize] == '#'
        && forest[checkrow as usize][subset[1] as usize] == '#'
    {
        return true;
    }
    false
}
