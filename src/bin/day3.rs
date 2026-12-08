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

    let mut i =0;
    for v in &forest {
        let mut j =0;
        let mut pos: Vec<i32> = Vec::new();
        for char in v {
            if *char == '#'{
                pos.push(j);
            }
            j+=1;
        }
        let mut subsets: Vec<Vec<i32>> = Vec::new();
        backtrack(&mut subsets, &mut Vec::new(), &pos, 0);
        for s in subsets{
            if checksquare(&forest, &s, i){
                count += 1;
            }
        }
        i+=1;
    }
    println!("Squares in forest {count}");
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
    if forest[checkrow as usize][subset[0] as usize] == '#' && forest[checkrow as usize][subset[1] as usize] == '#' {
        return true;
    }
    false
}