
pub fn solve() -> u64{
    calculate_test(std::fs::read_to_string("data.txt").unwrap())
}

fn calculate_test(sheet: String) -> u64{
    let times: Vec<_> = sheet.lines().nth(0).unwrap()
                        .split(":").nth(1).unwrap()
                        .split_ascii_whitespace()
                        .map(|x| x.parse::<u64>().unwrap())
                        .collect();
    let distances: Vec<_> = sheet.lines().nth(1).unwrap()
                        .split(":").nth(1).unwrap()
                        .split_ascii_whitespace()
                        .map(|x| x.parse::<u64>().unwrap())
                        .collect();

    (0..times.len()).into_iter()
                    .map(|i| rango_de_soluciones(times[i], distances[i]))
                    .product()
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
    use crate::part_1::{rango_de_soluciones, calculate_test};

    #[test]
    fn rangos() {
        assert_eq!(rango_de_soluciones(7, 9), 4);
        assert_eq!(rango_de_soluciones(15, 40), 8);
        assert_eq!(rango_de_soluciones(30, 200), 9);
    }

    #[test]
    fn ejemplo(){
        assert_eq!(calculate_test("Time:      7  15   30\nDistance:  9  40  200".into()), 288);
    }
}