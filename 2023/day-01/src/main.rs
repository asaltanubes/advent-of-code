
fn main() {
    println!("{}", problem_2())
}



fn problem_1() -> u32{
    std::fs::read_to_string("data.txt").unwrap()
            .split("\n")
            .map(|line| get_number(line).unwrap())
            .sum()

}


#[derive(Debug, Clone)]
pub struct NoNumberFound(String);

impl std::default::Default for NoNumberFound{
    fn default() -> Self {
        NoNumberFound(String::from("No numeric value inside the input string was found"))
    }
}

/// Given an input string returns the number corresponding to the
    /// first and last alphanumeric values.
    /// # Arguments
    /// input: input string
    /// 
    /// # Returns
    /// A Result<u32, ()>. 
    /// The u32 is the concatenation of the first alphanumeric value of a string
    /// An error variant is returned if there arent any numeric values in the string explaining the error
    /// 
    /// # Examples
    /// ```
    /// assert_eq!(get_number("a1b2c3"), Ok(13));
    /// assert_eq!(get_number("asdf3añsdlf"), Ok(3));
    /// assert!(get_number("").is_err());
    /// assert_eq!(get_number("12345"), Ok(15));
    /// 
    /// ```
pub fn get_number(input: &str) -> Result<u32, NoNumberFound>{
    if input.chars().filter(|x| x.is_numeric()).count() == 0{return Err(NoNumberFound::default());} 
    let mut iterator = input.chars().filter(|x| x.is_numeric());
    let mut stringres = String::new();
    
    stringres.push(iterator.next().unwrap());
    if let Some(value) = iterator.last(){
        stringres.push(value);
    }
    else{
        let c = stringres.chars().next().unwrap();
        stringres.push(c);
    }
    Ok(stringres.parse().unwrap())

}

pub fn problem_2() -> u32{
     std::fs::read_to_string("data.txt").unwrap()
            .split("\n")
            .map(|line| mod_get_number(line).unwrap())
            .sum()

}

pub fn mod_get_number(input: &str) -> Result<u32, NoNumberFound>{
    let input = input
                    .replace("one", "one1one")
                    .replace("two", "two2two")
                    .replace("three", "three3three")
                    .replace("four", "four4four")
                    .replace("five", "five5five")
                    .replace("six", "six6six")
                    .replace("seven", "seven7seven")
                    .replace("eight", "eight8eight")
                    .replace("nine", "nine9nine");
    
    get_number(& input)
}

#[cfg(test)]
mod tests{
    use super::{get_number, mod_get_number};
    #[test]
    fn crazy(){
        assert_eq!(2, 1+1);
    }
    #[test]
    fn ok_variants(){
        assert_eq!(get_number("a1b2c3").unwrap(), 13);
        assert_eq!(get_number("asdf3añsdlf").unwrap(), 33);
        assert_eq!(get_number("12345").unwrap(), 15);
    }

    #[test]
    fn err_variants(){
        assert!(get_number("").is_err());
        assert!(get_number("asdklfñasdkfavjbjd").is_err());
        assert!(get_number("sjdlfkñjasvb").is_err());
        assert!(get_number("jsakladfjakld.").is_err());
    }

    #[test]
    fn ok_variants_mod(){
        assert_eq!(mod_get_number("two1nine").unwrap(), 29);
        assert_eq!(mod_get_number("eightwothree").unwrap(), 83);
        assert_eq!(mod_get_number("abcone2threexyz").unwrap(), 13);
        assert_eq!(mod_get_number("xtwone3four").unwrap(), 24);
        assert_eq!(mod_get_number("4nineeightseven2").unwrap(), 42);
        assert_eq!(mod_get_number("zoneight234").unwrap(), 14);
        assert_eq!(mod_get_number("7pqrstsixteen").unwrap(), 76);
    }
}