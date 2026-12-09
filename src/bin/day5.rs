use regex::Regex;
use regex::RegexSet;
use std::collections::HashSet;
use std::env;
use std::fs;

fn main() {
    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/day5.txt");
    println!("In file {file_path}");

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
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
    let mut sumset: HashSet<i32> = HashSet::new();
    let mut inputs: Vec<String> = re
        .replace_all(&contents, "")
        .split(" ")
        .map(String::from)
        .collect();

    let mut commands: Vec<Vec<String>> = Vec::new();

    permutations(&mut commands, &mut Vec::new(), &mut inputs, 3);
    permutations(&mut commands, &mut Vec::new(), &mut inputs, 2);
    permutations(&mut commands, &mut Vec::new(), &mut inputs, 1);

    for command in &commands {
        let mut start = 0;
        for token in command {
            let regexes: Vec<Regex> = patterns.iter().map(|p| Regex::new(p).unwrap()).collect();
            match regexset.matches(&token).into_iter().next() {
                Some(0) => {
                    let caps = regexes[0].captures(&token).unwrap();
                    start *= 10;
                    start += caps[1].parse::<i32>().unwrap();
                }
                Some(1) => {
                    let caps = regexes[1].captures(&token).unwrap();
                    let a: i32 = caps[1].parse::<i32>().unwrap();
                    start *= a;
                }
                Some(2) => {
                    let caps = regexes[2].captures(&token).unwrap();
                    let a: i32 = caps[1].parse::<i32>().unwrap();
                    start /= a;
                }
                Some(3) => {
                    let caps = regexes[3].captures(&token).unwrap();
                    start = start
                        .to_string()
                        .replace(&caps[1], &caps[2])
                        .parse::<i32>()
                        .unwrap();
                }
                Some(4) => {
                    start = format!("{:o}", start).parse::<i32>().unwrap();
                }
                Some(5) => {
                    let mut s = start.to_string();
                    s.remove(s.len() - 1);
                    if s.len() == 0 {
                        start = 0;
                    } else {
                        start = s.parse::<i32>().unwrap();
                    }
                }
                _ => println!("unknown command"),
            }
        }
        sumset.insert(start);
    }
    let mut uniquesum = 0;
    for sum in sumset{
        uniquesum += sum;
    }
    println!("sum: {} ", uniquesum);
}

fn permutations(
    commands: &mut Vec<Vec<String>>,
    command: &mut Vec<String>,
    input: &mut Vec<String>,
    length: usize
) {
    if command.len() == length {
        commands.push(command.clone());
        return;
    }
    for i in 0..input.len() {
        command.push(input[i].clone());
        permutations(commands, command, input, length);
        command.pop();
    }
}
