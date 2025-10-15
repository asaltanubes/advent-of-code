
pub fn solve() -> u32{
    adjacent_numbers(& std::fs::read_to_string("data.txt").unwrap()).iter().sum()
}

pub fn adjacent_numbers(data: &str) -> Vec<u32>{
    let grid: Vec<Vec<char>> = data.lines().map(|x| x.chars().collect()).collect();
    let mut cursor: [usize; 2] = [0, 0];
    let mut result = Vec::new();
    
    while cursor[1]   < grid.len(){
        let line = &grid[cursor[1]];
        while cursor[0] < line.len(){
            if line[cursor[0]].is_numeric(){
                let (part, end_of_numer) = is_part_number(&cursor, &grid);
                if part {
                   let number: String = line[cursor[0]..=end_of_numer].iter().collect();
                   result.push(number.parse::<u32>().expect("Number parsing failed?!?!?!?!"));
                }
                cursor[0] = end_of_numer; 
            }
            cursor[0] += 1;
        }
        cursor[1] += 1;
        cursor[0] = 0;
    }
    result
}


fn is_part_number(index: &[usize;2], grid: &Vec<Vec<char>>) -> (bool, usize){
    let mut is_part = false;
    let mut final_index = index[0]; 
    'outer: for j in -1..=1{
        if let Some(line) = grid.get((index[1] as i32 + j) as usize){
            for i in -1..=1{
                if i == 0 && j == 0{
                continue
                }
                if let Some(val) = line.get((index[0] as i32 + i) as usize){
                    if ! val.is_numeric() && !(*val=='.'){
                        is_part = true;
                        break 'outer;
                    }
                }
            }
        }
    }

    if let Some(value) = grid[index[1]].get(index[0]+1){
        if value.is_numeric(){
            let mut nindex = index.clone();
            nindex[0] += 1;

            let (value, i) = is_part_number(&nindex, grid);
            is_part = is_part || value;
            final_index = i;
        }

    }
   (is_part, final_index) 
}