use std::fs::read_to_string;
use itertools::Itertools;
use regex::Regex;

fn main() {
    println!("{}", solution_2(read_to_string("input.txt").expect("what")));
}

fn solution_1(data: String) -> i64{
    Regex::new(r"mul\((\d+),(\d+)\)").unwrap().captures_iter(&data).map(|x| x.extract()).map(|(_, total)| match total { [a, b] => a.parse::<i64>().expect("what")*b.parse::<i64>().expect("what"), _=> unreachable!()}).sum() 
}

fn solution_2(mut data: String) -> i64{
    let mut state = true;
    let mut sum = 0;
    while !data.is_empty() {
        if state {
            let mut data_split = data.split("don't()");
            
            sum += solution_1(data_split.next().expect("whatinner").into());

            data = data_split.collect::<Box<[&str]>>().join("don't()");
            state=false;
        }
        else{
            data = data.split("do()").skip(1).collect::<Box<[&str]>>().join("do()");
            state=true;
        }
    }
    sum
}