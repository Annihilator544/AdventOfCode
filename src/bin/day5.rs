use regex::Regex;
use regex::RegexSet;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::time::Instant;
use std::vec;

fn main() {
    let start = Instant::now();
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day5.txt");
    println!("In file {file_path}");

    let mut contents =
        fs::read_to_string(file_path).expect("Should have been able to read the file");

    let commandmap: HashMap<String, Vec<i32>> = simplifyregex(&mut contents);

    let mut sumset: HashSet<i32> = HashSet::new();
    sumset.insert(0);

    let mut frontier: Vec<i32> = vec![0];

    while frontier.len() > 0 {
        let mut newlist: Vec<i32> = Vec::new();
        for x in frontier.drain(..) {
            for command in commandmap.keys() {
                let inputs = commandmap.get(command).unwrap();
                let mut start = x;
                match inputs[0] {
                    0 => {
                        let temp = start;
                        start *= 10;
                        start += inputs[1];
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    1 => {
                        let temp = start;
                        start *= inputs[1];
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    2 => {
                        let temp = start;
                        start /= inputs[1];
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    3 => {
                        let temp = start;
                        start = start
                            .to_string()
                            .replace(&inputs[1].to_string(), &inputs[2].to_string())
                            .parse::<i32>()
                            .unwrap();
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    4 => {
                        let temp = start;
                        start = format!("{:o}", start).parse::<i32>().unwrap();
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    5 => {
                        let temp = start;
                        let mut s = start.to_string();
                        s.remove(s.len() - 1);
                        if s.len() == 0 {
                            start = 0;
                        } else {
                            start = s.parse::<i32>().unwrap();
                        }
                        if start >= 10000 {
                            start = temp;
                        }
                    }
                    _ => println!("unknown command"),
                }
                if !sumset.contains(&start) {
                    newlist.push(start);
                    sumset.insert(start);
                }
            }
        }
        frontier = newlist;
    }

    let mut uniquesum: i128 = 0;
    for sum in sumset {
        uniquesum += sum as i128;
    }
    println!("sum: {} ", uniquesum);
    let elapsed = start.elapsed();
    println!("took {:?}", elapsed);
}

fn simplifyregex(contents: &mut String) -> HashMap<String, Vec<i32>> {
    let re = Regex::new(r"[\[\]]").unwrap();

    let patterns = [
        r"^(\d+)$",
        r"^\*(\d+)$",
        r"^/(\d+)$",
        r"^(\d+)->(\d+)$",
        r"^oct$",
        r"^bksp$",
    ];

    let regexset = RegexSet::new(patterns).unwrap();

    let mut commandmap: HashMap<String, Vec<i32>> = HashMap::new();

    let inputs: Vec<String> = re
        .replace_all(&contents, "")
        .split(" ")
        .map(String::from)
        .collect();

    for token in inputs {
        let regexes: Vec<Regex> = patterns.iter().map(|p| Regex::new(p).unwrap()).collect();
        match regexset.matches(&token).into_iter().next() {
            Some(0) => {
                let caps = regexes[0].captures(&token).unwrap();
                commandmap.insert(token.to_string(), vec![0, caps[1].parse::<i32>().unwrap()]);
            }
            Some(1) => {
                let caps = regexes[1].captures(&token).unwrap();
                commandmap.insert(token.to_string(), vec![1, caps[1].parse::<i32>().unwrap()]);
            }
            Some(2) => {
                let caps = regexes[2].captures(&token).unwrap();
                commandmap.insert(token.to_string(), vec![2, caps[1].parse::<i32>().unwrap()]);
            }
            Some(3) => {
                let caps = regexes[3].captures(&token).unwrap();
                commandmap.insert(
                    token.to_string(),
                    vec![
                        3,
                        caps[1].parse::<i32>().unwrap(),
                        caps[2].parse::<i32>().unwrap(),
                    ],
                );
            }
            Some(4) => {
                commandmap.insert(token.to_string(), vec![4, 0]);
            }
            Some(5) => {
                commandmap.insert(token.to_string(), vec![5, 0]);
            }
            _ => println!("unknown command"),
        }
    }
    commandmap
}
