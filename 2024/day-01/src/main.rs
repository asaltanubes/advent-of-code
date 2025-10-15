use std::fs::read_to_string;

fn main() {
    println!("{}", second_problem("input.txt"));
}

fn first_problem(file: &str)-> i64{
    let (mut left, mut right) = loader(file);
    left.sort();
    right.sort();
    left.into_iter().zip(right.into_iter()).map(|(l, r)| (l-r).abs()).sum()
    
}


fn second_problem(file: &str) -> i64{
    let (mut left, mut right) = loader(file);

    left.into_iter().map(|x| x*right.iter().filter(|y| **y==x).count()as i64).sum()
}


fn loader(file: &str) -> (Vec<i64>, Vec<i64>){
    let mut left = Vec::new();
    let mut right = Vec::new();
    let file = read_to_string(file).expect("what");
    for line in file.split("\n"){
        if line.trim().is_empty(){
            continue
        }
        let mut iter = line.split_ascii_whitespace().map(|x| x.parse::<i64>().unwrap());
        left.push(iter.next().expect("left what"));
        right.push(iter.next().expect("right what"));
    }
    (left, right)
}

