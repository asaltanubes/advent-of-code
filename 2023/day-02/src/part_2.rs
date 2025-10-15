use std::collections::HashMap;

pub fn solve() -> u32{
    analice_data(& std::fs::read_to_string("part_1.txt").unwrap())
}

pub fn analice_data(data: &str) -> u32{
    data.lines().map(|x| x.trim()).filter(|x| !x.is_empty())
        .map(|x| {let mut iter = x.split(":"); iter.next(); iter.next().unwrap()})
        .map(|x| power_of_the_game(x))
        .sum()
    
}

/// Given a game chechks if the game is possible using 12 red cubes, 13 green cubes and 14 blue cubes.
/// 
/// # Examples
/// ```
/// assert_eq!(is_the_game_possible("1 red; 1 red, 3 blue; 5 green", true)); 
/// ``` 
pub fn power_of_the_game(game: &str) -> u32{
    let hands: Vec<_> = game.split(";").map(|x| x.trim()).filter(|x| ! x.is_empty()).collect();

    let mut max_values: HashMap<String, u32> = HashMap::new();
    max_values.insert("red".into(), 0);
    max_values.insert("green".into(), 0);
    max_values.insert("blue".into(), 0);

    for hand in hands.into_iter(){
        for elem in hand.split(", "){
            let elem = elem.trim();
            let mut iter = elem.split(" ");
            let number = iter.next().expect("something failed").parse::<u32>().expect("number was expected");
            let color = iter.next().expect("color was expected").to_lowercase();

            if &number > max_values.get(& color).expect("Invalid color") {*max_values.get_mut(&color).unwrap() = number;}

        }
    }

    max_values.iter().fold(1, |acc, (_, val)| acc*val)
}
#[cfg(test)]
mod tests{
    use crate::part_2::{power_of_the_game, analice_data};

    #[test]
    fn test1(){
        assert_eq!(power_of_the_game("3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green"), 48);
    } 
    #[test]
    fn test2(){
        assert_eq!(power_of_the_game("1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue"), 12);
    }

    #[test]
    fn test3(){
        assert_eq!(power_of_the_game("8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red"), 1560);
    }

    #[test]
    fn test4(){
        assert_eq!(power_of_the_game("1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red"), 630);
    }

    #[test]
    fn test5(){
        assert_eq!(power_of_the_game("6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green"), 36);
    }  

    #[test]
    fn testgame(){
        assert_eq!(analice_data("Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green"), 2286);
    }
}