use std::collections::HashMap;
use std::cmp::Ordering;

pub fn solve() -> u64{
    number_of_steps(std::fs::read_to_string("data.txt").unwrap())
}

fn number_of_steps(input: String) -> u64{
    let directions = input.lines().nth(0).unwrap().chars()
            .map(|x| match x { 'R' => Direction::R, 'L' => Direction::L, _=> unreachable!()})
            .cycle()
            .enumerate()
            .map(|(i, v)| (i+1, v));

    let mut table = HashMap::with_capacity(input.lines().count());
    for line in input.lines().skip(1).filter(|x| !x.trim().is_empty()){
        let key: String = line.split("=").nth(0).unwrap().trim().into();
        let leftright: String = line.split("=").nth(1).unwrap()
                        .chars().filter(|x| *x!='(' && *x != ')').collect();

        let left: String = leftright.split(",").nth(0).unwrap().trim().into();
        let right: String = leftright.split(",").nth(1).unwrap().trim().into();

        table.insert(key, (left, right));
    }

    let mut cursors: Vec<&str> = table.keys().filter(|x| x.ends_with("A")).map(|x| x.as_ref()).collect();
        for (index, direction) in directions{
            cursors.iter_mut().for_each(|cursor| {
                let vals = table.get(*cursor).unwrap();
                *cursor = match direction{
                    Direction::L => &vals.0.as_ref(),
                    Direction::R => &vals.1.as_ref()
                };
            });

            if cursors.iter().all(|x| x.ends_with('Z')){
                return index as u64;
            }
        }
    
    unreachable!()
}

#[derive(Debug, Clone, Copy, Hash)]
enum Direction{
    L, 
    R
}

fn gcd(a: usize, b: usize) -> usize {
    match a.cmp(&b) {
        Ordering::Equal => a,
        Ordering::Less => {
            if a == 0 {
                b
            } else {
                gcd(a, b % a)
            }
        }
        Ordering::Greater => {
            if b == 0 {
                a
            } else {
                gcd(a % b, b)
            }
        }
    }
}

fn lcm(a: usize, b: usize) -> usize {
    a * b / gcd(a, b)
}
#[cfg(test)]
mod test{
    use crate::part_2::number_of_steps;

    #[test]
    fn test_example(){
        assert_eq!(number_of_steps("LR

11A = (11B, XXX)
11B = (XXX, 11Z)
11Z = (11B, XXX)
22A = (22B, XXX)
22B = (22C, 22C)
22C = (22Z, 22Z)
22Z = (22B, 22B)
XXX = (XXX, XXX)".into()), 6);
    }
}