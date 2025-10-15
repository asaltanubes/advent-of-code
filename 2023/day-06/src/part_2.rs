

pub fn solve() -> u64{
    calculate_test(std::fs::read_to_string("data.txt").unwrap())
}

fn calculate_test(sheet: String) -> u64{
    let times: u64 = sheet.lines().nth(0).unwrap()
                        .split(":").nth(1).unwrap()
                        .chars()
                        .filter(|x| ! x.is_whitespace()) 
                        .collect::<String>()
                        .parse::<u64>()
                        .unwrap();

    let distances: u64 = sheet.lines().nth(1).unwrap()
                        .split(":").nth(1).unwrap()
                        .chars()
                        .filter(|x| ! x.is_whitespace()) 
                        .collect::<String>()
                        .parse::<u64>()
                        .unwrap();

    // println!("{}---{}", times, distances);

    rango_de_soluciones(times, distances)
}

fn rango_de_soluciones(tiempo: u64, record: u64) -> u64{
    let t = tiempo as f64;
    let r = record as f64;
    let a = t/2.0;
    let b = (t.powi(2)-4.0*r).sqrt()/2.0;

    let left_edge = ((a-b).ceil() == a-b) as u64;
    let right_edge = ((a+b).ceil() == a+b) as u64;


    return ((a+b).floor() - (a-b).ceil()) as u64+1 - left_edge-right_edge;
}

#[cfg(test)]
mod test{
    use crate::part_2::calculate_test;
    #[test]
    fn example_2(){
        assert_eq!(calculate_test("Time:      7  15   30\nDistance:  9  40  200".into()), 71503);
    }
}