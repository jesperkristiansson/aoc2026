use std::io;
use std::collections::HashMap;

// #[derive(Debug)]
// struct Foo{
//     num: u32,
//     rest: String,
// }
//
// impl std::str::FromStr for Foo{
//     type Err = std::fmt::Error;
//
//     fn from_str(s: &str) -> Result<Self, Self::Err>{
//         let (num, rest) = s
//             .split_once(' ')
//             .ok_or(std::fmt::Error)?;
//
//         let num: u32 = num.parse().unwrap();
//         let rest: String = rest.parse().unwrap();
//
//         return Ok(Foo{ num: num, rest: rest});
//     }
// }

fn main(){
    let lines = io::stdin().lines();

    let mut counts = HashMap::new();

    for line_ in lines {
        let line = line_.unwrap();
        let num :u32 = line.trim().parse().unwrap();

        counts.entry(num).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut counts_vec: Vec<_> = counts.iter().collect();
    counts_vec.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let num_to_multiply = 3;

    let top_counts = counts_vec
        .iter()
        .take(num_to_multiply)
        .map(|(&num, _)| num);
    let top_prod: u32 = top_counts.product();
    println!("part 1: {}", top_prod);

    let bottom_counts = counts_vec
        .iter()
        .rev()
        .take(num_to_multiply)
        .map(|(&num, _)| num);
    let bottom_prod: u32 = bottom_counts.product();
    println!("part 2: {}", bottom_prod);
}
