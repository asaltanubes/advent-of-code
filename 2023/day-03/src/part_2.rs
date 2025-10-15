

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
           if line[cursor[0]] == '*'{
            if let Some(power) = is_gear(&cursor, &grid){
                result.push(power);
            }
           }
           cursor[0] += 1;
        }
        cursor[1] += 1;
        cursor[0] = 0;
    }
    result
}



fn is_gear(index: &[usize;2], grid: &Vec<Vec<char>>) -> Option<u32>{
    let mut numbers = Vec::new();
    for j in -1..=1{
        if let Some(line) = grid.get((index[1] as i32 + j) as usize){
            for i in -1..=1{
                if i==0 && j == 0{ continue; }
                if let Some(val) = line.get((index[0] as i32 + i) as usize){
                    if val.is_numeric(){
                        let num = get_number((index[0] as i32 + i) as usize, &line);
                        if ! numbers.contains(& num){
                            numbers.push(num);
                        }
                    }
                }
            }
        }
    }
    if numbers.len() == 2{
        return Some(numbers[0]*numbers[1]);
    }
    None
}


fn get_number(index: usize, line: &Vec<char>) -> u32{
   let mut head = index;
   let mut tail = index;

   while let Some(value) = line.get((head as i32-1) as usize){
        if !value.is_numeric(){
            break;
        }
        head -= 1;
   }

   while let Some(value) = line.get(tail +1){
    if !value.is_numeric(){
            break;
        }
    tail += 1;
   }

   line[head..=tail].iter().collect::<String>().parse().unwrap()
}