use std::fs::read_to_string;

fn main() {
    println!("{}", first_part(loader("input.txt")))
}

fn first_part(input: Vec<Vec<i32>>) -> i32{
    input.into_iter().filter(validate).count() as i32
}

fn validate(report: &Vec<i32>) -> bool{
    let deltas: Vec<_> = report.iter().zip(report.iter().skip(1)).map(|(a, b)| a-b).collect();
    let small_jump = deltas.iter().all(|x| if x.abs() > 3 || x.abs() < 1 {false} else {true}); 
    let monotonic = deltas.iter().zip(deltas.iter().skip(1)).all(|(a, b)| a*b>0);
    small_jump&&monotonic

}


fn loader(file: &str) -> Vec<Vec<i32>>{
    read_to_string(file).expect("what file").split("\n")
                        .map(|x| x.trim())
                        .filter(|x| !x.is_empty())
                        .map(|x| x.split_ascii_whitespace()
                                  .map(|x| x.parse::<i32>().expect("what")).collect::<Vec<_>>()).collect()
}

#[cfg(test)]
mod tests{
    use crate::validate;

    #[test]
    fn tests(){
        assert_eq!(validate(&vec![7,6,4,2,1]), true);
        assert_eq!(validate(&vec![1,2,7,8,9]), false);
        assert_eq!(validate(&vec![9,7,6,2,1]), false);
        assert_eq!(validate(&vec![1,3,2,4,5]), false);
        assert_eq!(validate(&vec![8,6,4,4,1]), false);
        assert_eq!(validate(&vec![1,3,6,7,9]), true);
    }
}