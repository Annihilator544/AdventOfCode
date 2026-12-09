use std::env;
use std::fs;

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day4.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut printercost: i32 = 0;

    for str in contents.lines() {
        let chararray: Vec<char> = str.trim().chars().collect();
        for i in 1..=chararray.len() {
            let mut verified: bool = false;
            let mut comparator: Vec<char> = Vec::new();
            for j in (0..chararray.len()).step_by(i) {
                let mut breakflag: bool = false;
                if comparator.is_empty() {
                    for k in j..i + j {
                        comparator.push(chararray[k]);
                    }
                } else {
                    for k in j..i + j {
                        if k == chararray.len() {
                            break;
                        }
                        if comparator[k - j] == '?' {
                            comparator[k - j] = chararray[k];
                            continue;
                        }
                        if chararray[k] == '?' {
                            continue;
                        }
                        if comparator[k - j] != chararray[k] {
                            breakflag = true;
                            break;
                        }
                    }
                }
                if breakflag {
                    verified = false;
                    break;
                } else {
                    verified = true;
                }
            }
            if verified {
                printercost += i as i32;
                break;
            }
        }
    }

    println!("Min printer cost: {}", printercost);
    let mut printercost: i32 = 0;
    let chararray: Vec<char> = contents
        .lines()
        .map(|x| x.trim().chars().collect::<Vec<char>>())
        .flatten()
        .collect();
    for i in 1..=chararray.len() {
        let mut verified: bool = false;
        let mut comparator: Vec<char> = Vec::new();
        for j in (0..chararray.len()).step_by(i) {
            let mut breakflag: bool = false;
            if comparator.is_empty() {
                for k in j..i + j {
                    comparator.push(chararray[k]);
                }
            } else {
                for k in j..i + j {
                    if k == chararray.len() {
                        break;
                    }
                    if comparator[k - j] == '?' {
                        comparator[k - j] = chararray[k];
                        continue;
                    }
                    if chararray[k] == '?' {
                        continue;
                    }
                    if comparator[k - j] != chararray[k] {
                        breakflag = true;
                        break;
                    }
                }
            }
            if breakflag {
                verified = false;
                break;
            } else {
                verified = true;
            }
        }
        if verified {
            printercost += i as i32;
            break;
        }
    }

    println!("Min printer cost: {}", printercost);
}
