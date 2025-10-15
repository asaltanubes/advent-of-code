use std::collections::HashMap;

pub fn solve() -> u32{
    analice_data(& std::fs::read_to_string("part_1.txt").unwrap())
}

pub fn analice_data(data: &str) -> u32{
    let data = data.lines().map(|x| x.trim()).filter(|x| !x.is_empty());
    let mut result = 0;
    for line in data{
        let mut iter = line.split(":");
        let id: u32 = iter.next().expect("\":\" were expected in line {line}")
                          .split(" ").filter(|x| x.trim().chars().all(|x| x.is_numeric())).next().expect("id expected").parse().unwrap();
        if is_the_game_possible(iter.next().expect("Expected game")){
            result += id;
        }
    }
    result
}

/// Given a game chechks if the game is possible using 12 red cubes, 13 green cubes and 14 blue cubes.
/// 
/// # Examples
/// ```
/// assert_eq!(is_the_game_possible("1 red; 1 red, 3 blue; 5 green", true)); 
/// ``` 
pub fn is_the_game_possible(game: &str) -> bool{
    let hands: Vec<_> = game.split(";").map(|x| x.trim()).filter(|x| ! x.is_empty()).collect();

    let mut max_values: HashMap<String, u32> = HashMap::new();
    max_values.insert("red".into(), 12);
    max_values.insert("green".into(), 13);
    max_values.insert("blue".into(), 14);

    for hand in hands.into_iter(){
        for elem in hand.split(", "){
            let elem = elem.trim();
            let mut iter = elem.split(" ");
            let number = iter.next().expect("something failed").parse::<u32>().expect("number was expected");
            let color = iter.next().expect("color was expected").to_lowercase();

            if &number > max_values.get(& color).expect("Invalid color") {return false}

        }
    }
    true
}

#[cfg(test)]
mod tests{
    use crate::part_1::{is_the_game_possible, analice_data};

    #[test]
    fn test1 (){
        assert!(is_the_game_possible("3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green"))
    }

    #[test]
    fn test2 (){
        assert!(is_the_game_possible("1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue"))
    }

        #[test]
    fn test3 (){
        assert!(!is_the_game_possible(" 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red"))
    }

    #[test]
    fn test4 (){
        assert!(!is_the_game_possible(" 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red"))
    }

    #[test]
    fn test5 (){
        assert!(is_the_game_possible(" 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green"))
    }

    #[test]
    fn testgame() {
        assert_eq!(analice_data("Game 1: 3 blue, 4 red; 1 red, 2 green, 6 blue; 2 green
Game 2: 1 blue, 2 green; 3 green, 4 blue, 1 red; 1 green, 1 blue
Game 3: 8 green, 6 blue, 20 red; 5 blue, 4 red, 13 green; 5 green, 1 red
Game 4: 1 green, 3 red, 6 blue; 3 green, 6 red; 3 green, 15 blue, 14 red
Game 5: 6 red, 1 blue, 3 green; 2 blue, 1 red, 2 green"), 8)
    }
}