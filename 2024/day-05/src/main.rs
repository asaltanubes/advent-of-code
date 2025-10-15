use std::{cmp::Ordering, collections::HashMap, fs::read_to_string};

fn main() {
    println!("{:?}", solution_2(read_to_string("input.txt").expect("file?")));
}

// fn solution_1(updates: Vec<Vec<i32>>, rules: HashMap<Vec<i32>>) -> i32{

// }

fn solution_1(data: String) -> i32{
    let mut updates: Vec<i32> = Vec::new();
    let mut rules: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut state = ParseStatus::Rules;

    for line in data.split("\n"){
        match state {
            ParseStatus::Rules => {
                if line.contains("|") {
                    let mut iter  =  line.split("|");
                    let left  = iter.next().unwrap().parse().unwrap();
                    let right = iter.next().unwrap().parse().unwrap();
                    let v     = rules.entry(left).or_insert(vec![]);
                    v.push(right);
                }
                else {
                    state = ParseStatus::Updates;
                }
            },
            ParseStatus::Updates => {
                if line.trim().is_empty(){continue;}
                let update: Vec<_> = line.split(",").map(|x| x.parse().unwrap()).collect();
                if update.is_sorted_by(|a, b| {
                    rules.get(a).map(|v| v.contains(b)).unwrap_or(false) || !rules.get(b).map(|v| v.contains(a)).unwrap_or(true)
                }){
                    updates.push(update[update.len()/2])
                }   
            }
        };
    }

    updates.iter().sum()
}

fn solution_2(data: String) -> i32{
    let mut updates: Vec<i32> = Vec::new();
    let mut rules: HashMap<i32, Vec<i32>> = HashMap::new();
    let mut state = ParseStatus::Rules;

    for line in data.split("\n"){
        match state {
            ParseStatus::Rules => {
                if line.contains("|") {
                    let mut iter  =  line.split("|");
                    let left  = iter.next().unwrap().parse().unwrap();
                    let right = iter.next().unwrap().parse().unwrap();
                    let v     = rules.entry(left).or_insert(vec![]);
                    v.push(right);
                }
                else {
                    state = ParseStatus::Updates;
                }
            },
            ParseStatus::Updates => {
                if line.trim().is_empty(){continue;}
                let mut update: Vec<_> = line.split(",").map(|x| x.parse().unwrap()).collect();
                if !update.is_sorted_by(|a, b| {
                    rules.get(a).map(|v| v.contains(b)).unwrap_or(false) || !rules.get(b).map(|v| v.contains(a)).unwrap_or(true)
                }){
                    update.sort_by(|a, b| {
                        if rules.get(a).map(|v| v.contains(b)).unwrap_or(false) || !rules.get(b).map(|v| v.contains(a)).unwrap_or(true){
                            Ordering::Greater
                        }
                        else{
                            Ordering::Less
                        }
                    });
                    updates.push(update[update.len()/2])
                } 
                
            }
        };
    }

    updates.iter().sum()
}
enum ParseStatus{
    Rules,
    Updates
}

