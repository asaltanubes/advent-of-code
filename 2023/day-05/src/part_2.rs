use itertools::{Itertools, izip};

pub fn solve() -> i64{
    lowest_location(std::fs::read_to_string("data.txt").unwrap())
}

#[derive(Debug)]
struct Maps{
    ret: Vec<i64>,
    inp: Vec<i64>,
    length: Vec<i64>
}

impl Maps{
    fn new(input: &str) -> Self{
       let mut ret = Vec::new();
       let mut inp = Vec::new();
       let mut length = Vec::new();
       for line in input.lines().filter(|x| !x.trim().is_empty()){
            let values: Vec<_> = line.split_ascii_whitespace().map(|x| x.parse::<i64>().unwrap()).collect();
            ret.push(values[0]);
            inp.push(values[1]);
            length.push(values[2]); 
        }
        Self{ret, inp, length}
    }

    fn direct_map(&self, x: i64) -> i64{
        for values in izip!(&self.ret, &self.inp, &self.length){
            if *values.2>x-*values.1 && *values.1 <= x{
                return (x-*values.1) + *values.0;
            }    
        }
        x
    }
    
    fn reverse_map(&self, x: i64) -> i64{
        for values in izip!(&self.ret, &self.inp, &self.length){
            if *values.2>x-*values.0 && *values.0 <= x{
                return (x-values.0) + values.1;
            }    
        }
        x
    }
}

pub fn lowest_location(input: String) -> i64{
    let seeds: Vec<_> = input.lines().nth(0).unwrap().split(":")
                                .nth(1)
                                .expect("No seeds found")
                                .split_ascii_whitespace()
                                .tuples()
                                .map(|(start, length)| {
                                    let start: i64 = start.parse().unwrap();
                                    let end: i64 = length.parse::<i64>().unwrap() + start;
                                    start..end
                                })
                                .collect();
    
    let mut maps = Vec::new();
    for map in input.split("\r\n\r\n").filter(|x| ! x.trim().is_empty()).skip(1){
        maps.push(Maps::new(map.split(":").nth(1).unwrap()));
    }
    
    maps.reverse();

    let mut i = -1;
    let mut seed = -1;
    while ! seeds.iter().any(|x| x.contains(& seed)) {
        i += 1;
        seed = maps.iter().fold(i, |acc, map| map.reverse_map(acc));
    }

    i
    
}

// pub fn lowest_location(input: String) -> i64{
//     let mut seeds: Box<dyn Iterator<Item=i64>> = Box::new(input.lines().nth(0).unwrap().split(":")
//     .nth(1)
//     .expect("No seeds found")
//     .split_ascii_whitespace()
//     .tuples()
//     .map(|(start, length)| {
//         let start: i64 = start.parse().unwrap();
//         let end: i64 = length.parse::<i64>().unwrap() + start;
//         start..end
//     })
//     .flatten());


//     // println!("{seeds:?}");


//     // println!("{:?}", input.split("\r\n\r\n").filter(|x| ! x.trim().is_empty()).collect::<Vec<_>>());

//     for map in input.split("\r\n\r\n").filter(|x| ! x.trim().is_empty()).skip(1){
//         // println!("{}", map);
//         seeds = Box::new((seeds).map(|x| map_interpreter(map.split(":").nth(1).unwrap(), x)));
//         // seeds.iter_mut().for_each(|x| *x = map_interpreter(map.split(":").nth(1).unwrap(), *x));
//     }
//     // println!("{:?}", seeds);
//     seeds.min().unwrap() 
// }

pub fn map_interpreter(inputmap: &str, x: i64) -> i64{
       for line in inputmap.lines().filter(|x| !x.trim().is_empty()){
            let values: Vec<_> = line.split_ascii_whitespace().map(|x| x.parse::<i64>().unwrap()).collect();
            if values[2]>x-values[1] && values[1] <= x{
                return (x-values[1]) + values[0];
            }
       } 
       x
    
}

pub fn reverse_map_interpreter(inputmap: &str, x: i64) -> i64{
       for line in inputmap.lines().filter(|x| !x.trim().is_empty()){
            let values: Vec<_> = line.split_ascii_whitespace().map(|x| x.parse::<i64>().unwrap()).collect();
            if values[2]>x-values[0] && values[0] <= x{
                return (x-values[0]) + values[1];
            }
       } 
       x
 
}

#[cfg(test)]
mod test{
    use crate::part_2::{lowest_location, reverse_map_interpreter, Maps};
    #[test]
    fn test_2(){
        let input = "seeds: 79 14 55 13\r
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
        assert_eq!(lowest_location(input), 46);
    }

    #[test]
    fn reverse_test(){
        let map = Maps::new("50 98 2\n52 50 48");

        for i in 1..100{
            assert_eq!(map.reverse_map(map.direct_map(i)), i);
        }
    }
}