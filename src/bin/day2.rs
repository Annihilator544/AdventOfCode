use std::collections::HashMap;
use std::{env, fs};

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day2.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    // let contents = "roygbvroygbvroygbv";

    let mut charmap: HashMap<char, i32> = HashMap::new();
    let mut charfrequency: HashMap<char, i32> = HashMap::new();
    charmap.insert('r', 0);
    charmap.insert('o', 1);
    charmap.insert('y', 2);
    charmap.insert('g', 3);
    charmap.insert('b', 4);
    charmap.insert('v', 5);
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let mut grid: Vec<Vec<i32>> = vec![vec![0; 6]; 6];
    for row in grid.iter_mut() {
        v.rotate_right(1);
        row[0] = v[0];
        row[1] = v[1];
        row[2] = v[2];
        row[3] = v[3];
        row[4] = v[4];
        row[5] = v[5];
    }
    let mut previous = 'r';
    let mut sum = 0;

    for char in contents.chars() {
        sum +=
            grid[*charmap.get(&previous).unwrap() as usize][*charmap.get(&char).unwrap() as usize];
        let count = charfrequency.entry(char).or_insert(0);
        *count += 1;
        previous = char;
    }

    println!("Robot Travel Distance {}", sum);

    v.rotate_right(1);
    previous = 'r';
    let mut dist = 6;
    let mut maxsum = 0;

    while !charfrequency.is_empty() {
        if let Some(&frequency) = charfrequency.get(&previous) {
            maxsum += (frequency - 1) * 6 + dist;
        }
        charfrequency.remove(&previous);

        let mut maxdist = 0;
        let mut next = None;
        for (&key, _) in &charfrequency {
            let distance = grid[*charmap.get(&previous).unwrap() as usize]
                [*charmap.get(&key).unwrap() as usize];
            if distance > maxdist {
                maxdist = distance;
                next = Some(key);
            }
        }

        if let Some(next) = next {
            previous = next;
            dist = maxdist;
        } else {
            break;
        }
    }

    println!("Maxsum {maxsum}");
}
