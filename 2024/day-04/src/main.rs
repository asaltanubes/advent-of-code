use std::fs::read_to_string;

use itertools::Itertools;
fn main() {
    println!("{}", solution_2(read_to_string("input.txt").expect("what input")));
}


fn solution_1(data: String) -> i32{
    let directions: Vec<(i32, i32)> = (-1..=1).cartesian_product(-1..=1).filter(|t| *t!=(0, 0)).collect();
    let chars: Vec<Vec<_>> = data.split("\n").map(|x| x.trim())
                                             .filter(|x| !x.is_empty())
                                             .map(|x| x.chars().collect::<Vec<_>>()).collect();
    
    let word: Vec<_> = "XMAS".chars().collect();
    let mut correct_instances: i32 = 0;
    
    for j in 0..chars.len(){
        for i in 0..chars[j].len(){
            if chars[j][i] == word[0]{
                for dir in directions.iter(){
                    let mut correct_direction = true;
                    'word: for k in 1..word.len(){
                        if let Some(line) = chars.get((j as i32+k as i32*dir.1) as usize){
                            if let Some(c) = line.get((i as i32+k as i32*dir.0) as usize){
                                if *c != word[k]{
                                    correct_direction = false;
                                    break 'word;
                                }
                            }
                            else{ 
                                correct_direction=false;
                                break 'word;
                            }
                        }
                        else{
                            correct_direction= false;
                            break 'word;
                        }
                    }
                    if correct_direction{
                        correct_instances += 1;
                    }
                }
            }
        }
    }
    correct_instances

}

fn solution_2(data: String) -> i32{
    let directions: Vec<(i32, i32)> = [-1, 1_i32].iter().cartesian_product([-1, 1_i32].iter()).map(|x| (*x.0, *x.1)).collect();
    let chars: Vec<Vec<_>> = data.split("\n").map(|x| x.trim())
                                             .filter(|x| !x.is_empty())
                                             .map(|x| x.chars().collect::<Vec<_>>()).collect();
    
    let mut correct_instances: i32 = 0;
    
    for j in 1..(chars.len()-1){
        for i in 1..(chars[j].len()-1){
            if chars[j][i] == 'A'{
                let mut m_s = 0;
                let mut x_s = 0;
                for dir in directions.iter(){
                    let c = chars[(j as i32+dir.1) as usize][(i as i32+dir.0) as usize];
                    if c == 'M'{
                        m_s += 1;
                    }
                    if c == 'S'{
                        x_s += 1;
                    }
                
                }
                if m_s == 2 && x_s == 2{
                    if chars[j-1][i-1] as u8 + chars[j+1][i+1] as u8 == 'M' as u8 + 'S' as u8{
                        correct_instances += 1;
                    }
                }
            }
        }
    }
    correct_instances
}

#[cfg(test)]
mod tests{
    use crate::{solution_1, solution_2};
    #[test]
    fn test_1(){
        assert_eq!(solution_1(
"MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX".into()), 18);
    }

    #[test]
    fn test_2(){
        assert_eq!(solution_2(
".M.S......
..A..MSMS.
.M.S.MAA..
..A.ASMSM.
.M.S.M....
..........
S.S.S.S.S.
.A.A.A.A..
M.M.M.M.M.
..........".into()
), 9)
    }
}