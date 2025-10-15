


struct LagrangeInterpolator{
    values: Vec<i64>
}



impl LagrangeInterpolator{
    fn new(values: Vec<i64>) -> Self{
        Self{values}
    } 

    fn evaluate(&self, x: i64) -> i64{
        let l = (0..(self.values.len() as i64)).into_iter()
                .map(|n| (0..(self.values.len() as i64)).into_iter().filter(|m| *m!=n).map(|m| (x-m)/(n-m)).product::<i64>());
        
        self.values.iter().zip(l).map(|(a, b)| a*b).sum()
    }

    fn next_value(&self) -> i64{
        self.evaluate(self.values.len() as i64)
    }

}

pub fn test(){
    println!("{}", (LagrangeInterpolator::new(vec![0, 3, 6, 9, 12, 15])).next_value())
}