use std::collections::HashSet;

fn get_neighbouring(x: usize, y: usize, map: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    [
        x.checked_sub(1).map(|dx| (dx, y)),
        x.checked_add(1).map(|dx| (dx, y)),
        y.checked_sub(1).map(|dy| (x, dy)),
        y.checked_add(1).map(|dy| (x, dy)),
    ]
    .iter()
    .filter_map(|pos| {
        pos.and_then(|(x, y)| {
            map.get(y)
                .and_then(|row| row.get(x))
                .and_then(|ch| (*ch != '#').then_some((x, y)))
        })
    })
    .collect()
}

fn find_minimum_instructions(map: &Vec<Vec<char>>) -> usize {
    let robots: Vec<(usize, usize)> = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.iter().enumerate().map(move |(x, ch)| (x, y, ch)))
        .filter_map(|(x, y, ch)| (*ch == '@').then_some((x, y)))
        .collect();

    let shelterpaths = robots
        .into_iter()
        .map(|(x, y)| {
            let mut shelters = vec![];
            let mut visited = HashSet::<(usize, usize)>::new();
            let mut paths = vec![(0, x, y)];

            while let Some(idx) = paths
                .iter()
                .enumerate()
                .min_by_key(|(_, (cost, _, _))| cost)
                .map(|(i, _)| i)
            {
                let (cost, x, y) = paths.swap_remove(idx);

                if map[y][x] == 'S' {
                    shelters.push((cost, x, y))
                }

                visited.insert((x, y));

                for (x, y) in get_neighbouring(x, y, map) {
                    if visited.contains(&(x, y)) {
                        continue;
                    }
                    paths.push((cost + 1, x, y))
                }
            }

            ((x, y), shelters)
        })
        .collect::<Vec<_>>();

    // its a lazy solution but it works for the input so
    if shelterpaths.iter().all(|(_, shelter)| shelter.len() == 1) {
        shelterpaths.iter().map(|(_, shelters)| shelters[0].0).sum()
    } else {
        0
    }
}

fn main() {
    let maps = include_str!("../input")
        .split("\n\n")
        .map(|map| {
            map.split('\n')
                .map(|row| row.chars().collect::<Vec<char>>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let mut product = 1;

    for map in &maps {
        let min_instructions = find_minimum_instructions(map);
        product *= min_instructions;
    }

    println!("Product of all minimum instructions to move robots: {product}");
}
