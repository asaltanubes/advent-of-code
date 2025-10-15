mod part_1;
mod part_2;
fn main() {
    println!("{}", part_2::solve());
    // println!("{:?}", part_2::HandOfCards::try_from("JJJJJ").ok().unwrap().hand_kind());
}
