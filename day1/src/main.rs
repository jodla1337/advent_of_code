use std::collections::HashMap;

fn main() {
    let inputs = include_str!("../input").split_whitespace().map(|x| x.parse::<u32>().unwrap());
    let mut counter = HashMap::<u32, u32>::new();

    for input in inputs {
        *counter.entry(input).or_insert(0) += 1;
    }

    let mut counter: Vec<_> = counter.into_iter().collect();
    counter.sort_by(|(_, c1), (_, c2)| c1.cmp(c2));

    let least3: u32 = counter.iter().take(3).map(|(id, _)| id).product();

    counter.reverse();
    let top3: u32 = counter.iter().take(3).map(|(id, _)| id).product();

    println!("TOP 3 product: {top3}");
    println!("LEAST 3 product: {least3}");
}
