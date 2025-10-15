use itertools::Itertools;


pub fn solve() -> u64{
    analice_data(std::fs::read_to_string("data.txt").unwrap())
}



fn analice_data(data: String) -> u64{
    let mut hands: Vec<(HandOfCards, u64)> = data.lines()
            .map(|line| {
                let cards = HandOfCards::try_from(line.split_ascii_whitespace().nth(0).unwrap()).ok().unwrap();
                let apuestas = line.split_ascii_whitespace().nth(1).unwrap().parse::<u64>().unwrap(); 
                (cards, apuestas)
            }).collect::<Vec<_>>();
    hands.sort_by(|(hand_a, _), (hand_b, _)| hand_a.cmp(hand_b));
    // println!("{:?}", hands.iter().enumerate().map(|(i, (hand, bid))| (i+1, String::from(hand), hand.hand_kind())).collect::<Vec<_>>());
    // dbg!(hands.iter().map(|(hand, _)| String::from(hand)).collect::<Vec<_>>());
    hands.iter().map(|(_, bid)| bid).enumerate().map(|(i, bid)| ((i as u64)+1)*bid).sum()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandOfCards{
    cards: [Cards; 5]
}

impl HandOfCards{
    pub fn hand_kind(&self) -> HandKind{
        let hand: Vec<Cards> = if self.cards.contains(&Cards::J){
            let frecuency_of_best_card = self.cards.iter().map(|c| self.cards.iter().filter(|y| y==&c).count()).max().unwrap();
            let mut most_frecuent_cards: Vec<_> = self.cards.iter().filter(|c| self.cards.iter().filter(|x| x==c).count()==frecuency_of_best_card).collect();
            most_frecuent_cards.sort_by(|a, b| b.cmp(a));
            self.cards.iter().map(|x| if x!=&Cards::J {*x} else {*most_frecuent_cards[0]}).collect()
        }
        else{
            self.cards.iter().map(|x| *x).collect()
        };
        let number_of_elements = hand.iter().unique().count();
        match number_of_elements{
            5 => return HandKind::HighCard,
            4 => return HandKind::OnePair,
            1 => return HandKind::FiveOfAKind,
            // four of a kind or full house
            2 => match hand.iter().map(|x| (x==&hand[0]) as u8).sum(){
                4|1 => return HandKind::FourOfAKind,
                3|2 => return HandKind::FullHouse,
                _ => unreachable!()
            },
            // two pair or three of a kind
            3 => match hand.iter().dedup().map(|x| hand.iter().filter(|y| y==&x).count()).max().unwrap(){
                3 => return HandKind::ThreeOfAKind,
                2 => return HandKind::TwoPair,
                _ => unreachable!()
            },
            _ => unreachable!()
        }
    }
}

impl Ord for HandOfCards{
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl PartialOrd for HandOfCards{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        use std::cmp::Ordering;
        let ord = self.hand_kind().cmp(&other.hand_kind());
        if ord != Ordering::Equal{
            return Some(ord);
        }
        if let Some(comp) = self.cards.iter().zip(other.cards.iter())
                .map(|(s, o)| s.cmp(o))
                .filter(|c| c != &Ordering::Equal)
                .nth(0){
                    return Some(comp)
                }
        return Some(Ordering::Equal)
    }
}

impl TryFrom<&str> for HandOfCards{
    type Error = ();
    fn try_from(value: &str) -> Result<Self, Self::Error> {
       if value.len() != 5 {return Err(())} 
       let cards:Vec<_> = value.chars().map(|x| Cards::try_from(x).ok().unwrap()).collect();
       let cards = [cards[0], cards[1], cards[2], cards[3], cards[4]];
       Ok(Self{cards})
    }
}

impl From<&HandOfCards> for String{
    fn from(value: &HandOfCards) -> Self {
       value.cards.iter().map(|x| String::from(x)).collect() 
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandKind{
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    FullHouse,
    FourOfAKind,
    FiveOfAKind
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Cards{
    J,
    Number(u8),
    T,
    Q,
    K,
    A
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotValidChar{
    OutOfBounds(char),
    InvalidSymbol(char)
}

impl TryFrom<char> for Cards{
    type Error = NotValidChar;
    fn try_from(value: char) -> Result<Self, Self::Error> { 
        if value.is_numeric(){
            let num = value as u8 - b'0';
            if (2..=9).contains(&num){
                return Ok(Cards::Number(num));
            }
            return Err(NotValidChar::OutOfBounds(value));
        }
        else{
            match value.to_uppercase().to_string().as_ref(){
                "A" => return Ok(Cards::A),
                "K" => return Ok(Cards::K),
                "Q" => return Ok(Cards::Q),
                "J" => return Ok(Cards::J),
                "T" => return Ok(Cards::T),
                _ => return Err(NotValidChar::InvalidSymbol(value))
            }
        }
    }
}

impl From<&Cards> for String{
    fn from(value: &Cards) -> Self {
        match value{
            Cards::A         => return "A".into(),
            Cards::K         => return "K".into(),
            Cards::Q         => return "Q".into(),
            Cards::J         => return "J".into(),
            Cards::T         => return "T".into(),
            Cards::Number(n) => return format!("{n}").into()
        }
    }
}

#[cfg(test)]
mod test{
    use crate::part_2::{Cards, analice_data};


    #[test]
    fn example(){
        assert_eq!(analice_data("32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483".into()), 5905);
    }

    #[test]
    fn card_construction() {
        use Cards::*;
        assert_eq!(Cards::try_from('A'), Ok(A));
        assert_eq!(Cards::try_from('a'), Ok(A));

        assert_eq!(Cards::try_from('K'), Ok(K));
        assert_eq!(Cards::try_from('k'), Ok(K));

        assert_eq!(Cards::try_from('Q'), Ok(Q));
        assert_eq!(Cards::try_from('q'), Ok(Q));

        assert_eq!(Cards::try_from('J'), Ok(J));
        assert_eq!(Cards::try_from('j'), Ok(J));

        assert_eq!(Cards::try_from('T'), Ok(T));
        assert_eq!(Cards::try_from('t'), Ok(T));

        for i in 2..10{
            assert_eq!(Cards::try_from((i+b'0') as char), Ok(Number(i)));
        }
    }
}