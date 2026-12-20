use std::io;
use std::collections::HashMap;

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
    let prod: u32 = top_counts.product();
    println!("{}", prod);
}
