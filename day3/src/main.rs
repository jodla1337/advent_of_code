use std::env::join_paths;

fn main() {
    let input = include_str!("../input").trim();

    let now = std::time::Instant::now();

    let x_max = input.split_whitespace().next().unwrap().len() - 1;

    let mut squares = 0;
    // let mut rotated_squares = 0;
    let mut forest: Vec<Vec<bool>> = vec![];

    let mut y = 0;
    for line in input.split_whitespace() {
        forest.push(vec![]);
        let mut x = 0;
        for cell in line.chars() {
            match cell {
                '.' => forest[y].push(false),
                '#' => {
                    // stara wersja
                    // for dx in row
                    //     .iter()
                    //     .enumerate()
                    //     .filter_map(|(dx, &istree)| (istree && x - dx <= y).then_some(dx))
                    // {
                    //     let distance = x - dx;
                    //     if forest[y - distance][x] && forest[y - distance][dx] {
                    //         squares += 1;
                    //     }
                    // }

                    for dx in 1..=x.min(y) {
                        for dy in 0..=(y - dx).min(x_max - x) {
                            if [
                                forest[y - dy][x - dx],
                                true,
                                forest[y - dy - dx][x - dx + dy],
                                forest[y - dx][x + dy],
                            ]
                            .into_iter()
                            .all(|istree| istree)
                            {
                                squares += 1;
                                // rotated_squares += 1;
                            };
                        }
                    }
                    forest[y].push(true);
                }
                _ => panic!("bad input"),
            }
            x += 1;
        }
        // forest.push(row);
        y += 1;
    }

    println!("time: {}ms", now.elapsed().as_millis());

    println!("there are {squares} squares");
    // println!("there are {squares} not rotated squares");
    // println!("there are {rotated_squares} rotated squares");
    // println!("there are {} squares", squares + rotated_squares);
}
