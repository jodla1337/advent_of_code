use std::collections::HashMap;

fn main() {
    let input = include_str!("../input").trim();

    get_distance(input);

    println!("Rearranging...");
    let rearranged = rearrange(input);
    get_distance(&rearranged);
}

fn get_distance(input: &str) {
    let input_iter = input
        .chars()
        .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => unreachable!("bad input char: {c}"),
        });

    let mut curr = 0;
    let mut distance = 0;

    for instruction in input_iter {
        distance += instruction - curr;
        if instruction <= curr {
            distance += 6
        }
        curr = instruction;
    }

    println!("total distance: {distance}");
}

fn rearrange(input: &str) -> String {
    let mut counter = input
        .chars()
        .map(|c| match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => unreachable!("bad input char: {c}"),
        })
        .fold(HashMap::new(), |mut acc, c| {
            *acc.entry(c).or_insert(0) += 1;
            acc
        });

    let mut rearranged = String::new();
    let mut position = 0;

    while !counter.is_empty() {
        for i in 0..5 {
            let waypoint = ((6 + position - i) % 6);
            if let Some(count) = counter.remove(&waypoint) {
                rearranged.push_str(&format!("{waypoint}").repeat(count));
                position = waypoint;
                break;
            };
        }
    }

    rearranged
        .chars()
        .map(|c| match c {
            '0' => 'r',
            '1' => 'o',
            '2' => 'y',
            '3' => 'g',
            '4' => 'b',
            '5' => 'v',
            _ => unreachable!(),
        })
        .collect()
}
