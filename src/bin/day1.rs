use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day1.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");
    let mut map: HashMap<i32,i32> = HashMap::new();
    for word in contents.lines() {
        let int: i32 = word.trim().parse().expect("Failed to parse");
        let count = map.entry(int).or_insert(0);
        *count += 1;
    }

    let mut count_vec: Vec<(&i32, &i32)> = map.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    let mut maxsol: i32 =1;
    for x in 0..3 {
        maxsol *= count_vec[x].0;
    }
    println!("Max frequency multiplication{}", maxsol);
    count_vec.reverse();
    let mut minsol: i32 =1;
    for x in 0..3 {
        minsol *= count_vec[x].0;
    }
    println!("Max frequency multiplication{}", minsol);
}