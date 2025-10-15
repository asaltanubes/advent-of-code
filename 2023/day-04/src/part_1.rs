
pub fn solve() -> u32{
    total_value(std::fs::read_to_string("data.txt").unwrap())
}

fn total_value(values: String) -> u32{
    values.lines().map(|line| {
        evaluate_card(line.split(":").nth(1).unwrap())
    }).sum()
}

fn evaluate_card(values: &str) -> u32{
    let mut iter = values.split("|");
    let scratch_values: Vec<_> = iter.next().unwrap().split_ascii_whitespace().collect();
    let winning_values: Vec<_> = iter.next().unwrap().split_ascii_whitespace().collect();
    
    let number_of_correct_values = scratch_values.iter().filter(|x| winning_values.contains(x)).count();
    if number_of_correct_values == 0{
        return 0;
    }

    return 2_u32.pow((number_of_correct_values-1) as u32);
}


#[cfg(test)]
mod tests{
    use crate::part_1::{evaluate_card, total_value};

    #[test]
    fn test_1(){
        assert_eq!(evaluate_card(
" 41 48 83 86 17 | 83 86  6 31 17  9 48 53"
        ), 8)
    }
    #[test]
    fn test_2(){
        assert_eq!(evaluate_card(
" 13 32 20 16 61 | 61 30 68 82 17 32 24 19"
        ), 2)
    }
    #[test]
    fn test_3(){
        assert_eq!(evaluate_card(
"  1 21 53 59 44 | 69 82 63 72 16 21 14  1"
        ), 2)
    }
    #[test]
    fn test_4(){
        assert_eq!(evaluate_card(
" 41 92 73 84 69 | 59 84 76 51 58  5 54 83"
        ), 1)
    }
    #[test]
    fn test_5(){
        assert_eq!(evaluate_card(
" 87 83 26 28 32 | 88 30 70 12 93 22 82 36"
        ), 0)
    }
    #[test]
    fn test_6(){
        assert_eq!(evaluate_card(
" 31 18 13 56 72 | 74 77 10 23 35 67 36 11"
        ), 0)
    }

    #[test]
    fn test_example(){
        assert_eq!(total_value("Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11".into()), 13);
    }
}