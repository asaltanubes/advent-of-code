use std::collections::HashMap;

pub fn solve() -> u64{
    number_of_steps(std::fs::read_to_string("data.txt").unwrap())
}

fn number_of_steps(input: String) -> u64{
    let directions = input.lines().nth(0).unwrap().chars()
            .map(|x| match x { 'R' => Direction::R, 'L' => Direction::L, _=> unreachable!()})
            .cycle().enumerate()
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
    let mut cursor = "AAA";
    for (index, direction) in directions{
        let vals = table.get(cursor).unwrap();
        cursor = match direction{
            Direction::L => vals.0.as_ref(),
            Direction::R => vals.1.as_ref()
        };

        if cursor == "ZZZ"{
            return index as u64;
        }
    }

    unreachable!();
}

#[derive(Debug, Clone, Copy, Hash)]
enum Direction{
    L, 
    R
}



#[cfg(test)]
mod test{
    use crate::part_1::number_of_steps;

    #[test]
    fn test_1(){
        assert_eq!(
            number_of_steps("RL

AAA = (BBB, CCC)
BBB = (DDD, EEE)
CCC = (ZZZ, GGG)
DDD = (DDD, DDD)
EEE = (EEE, EEE)
GGG = (GGG, GGG)
ZZZ = (ZZZ, ZZZ)".into()), 2
        );
    }
    
    #[test]
    fn test_2(){
        assert_eq!(
            number_of_steps("LLR

AAA = (BBB, BBB)
BBB = (AAA, ZZZ)
ZZZ = (ZZZ, ZZZ)".into()), 6
        );
    }
}