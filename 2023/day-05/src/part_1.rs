
pub fn solve() -> i64{
    println!("as");
    lowest_location(std::fs::read_to_string("data.txt").unwrap())
}

pub fn lowest_location(input: String) -> i64{
    let mut seeds: Vec<_> = input.lines().nth(0).unwrap().split(":")
    .nth(1)
    .expect("No seeds found")
    .split_ascii_whitespace()
    .map(|x| x.parse::<i64>().unwrap()).collect();

    // println!("{:?}", input.split("\n \r\n").filter(|x| ! x.trim().is_empty()).collect::<Vec<_>>());

    for map in input.split("\r\n\r\n").filter(|x| ! x.trim().is_empty()).skip(1){
        println!("{}", map);
        seeds.iter_mut().for_each(|x| *x = map_interpreter(map.split(":").nth(1).unwrap(), *x));
    }
    seeds.into_iter().min().unwrap() 
}

pub fn map_interpreter(inputmap: &str, x: i64) -> i64{
       for line in inputmap.lines().filter(|x| !x.trim().is_empty()){
            let values: Vec<_> = line.split_ascii_whitespace().map(|x| x.parse::<i64>().unwrap()).collect();
            if values[2]>x-values[1] && values[1] <= x{
                return (x-values[1]) + values[0];
            }
       } 
       x
    
}

#[cfg(test)]
mod test{
    use crate::part_1::lowest_location;

    #[test]
    fn test_1(){
        let input_test = "seeds: 79 14 55 13\r
\r
seed-to-soil map:
50 98 2
52 50 48\r
\r
soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15\r
\r
fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4\r
\r
water-to-light map:
88 18 7
18 25 70\r
\r
light-to-temperature map:
45 77 23
81 45 19
68 64 13\r
\r
temperature-to-humidity map:
0 69 1
1 0 69\r
\r
humidity-to-location map:
60 56 37
56 93 4".into();
        assert_eq!(lowest_location(input_test), 35);
    }
}