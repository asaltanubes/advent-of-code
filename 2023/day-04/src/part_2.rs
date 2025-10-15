

pub fn solve() -> u32{
    number_of_scratch_cards(std::fs::read_to_string("data.txt").unwrap())
    
}

fn number_of_scratch_cards(values: String) -> u32{
    let values: Vec<_> = values.lines().map(|line| {
        matching_numbers(line.split(":").nth(1).unwrap())
    }).collect();
    let mut copies: Vec<u32> = values.iter().map(|_| 1).collect();

    values.iter().enumerate().map(|(i, val)|{
        // println!("{} {} {}", i, val, copies[i]);
        for j in (i+1)..=(i+*val as usize){
            copies[j] += copies[i];
        }
        copies[i]
    }).sum()
    // copies.iter().sum()
}

fn matching_numbers(values: &str) -> u32{
    let mut iter = values.split("|");
    let scratch_values: Vec<_> = iter.next().unwrap().split_ascii_whitespace().collect();
    let winning_values: Vec<_> = iter.next().unwrap().split_ascii_whitespace().collect();
    
    scratch_values.iter().filter(|x| winning_values.contains(x)).count() as u32
}


#[cfg(test)]
mod tests{
    use crate::part_2::number_of_scratch_cards;

   #[test]
   fn test_example_2(){
    assert_eq!(number_of_scratch_cards(
        "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11".into()
    ), 30);
   } 
}