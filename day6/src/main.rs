use std::collections::HashMap;

fn main() {
    let input = include_str!("../input")
        .trim()
        .split_ascii_whitespace()
        .map(|line| {
            let (node, conns) = line.split_once('-').expect("invalid input");

            (
                node.parse::<usize>().expect("invalid input"),
                conns
                    .split(',')
                    .map(|conn| conn.parse::<usize>().expect("invalid_input")),
            )
        });

    let mut conns_map = HashMap::<usize, Vec<usize>>::new();

    for (node, conns) in input {
        conns_map
            .entry(node)
            .or_insert(Vec::with_capacity(4))
            .extend(conns.clone());

        for conn in conns {
            conns_map
                .entry(conn)
                .or_insert(Vec::with_capacity(4))
                .push(node);
        }
    }

    let grid = build_a_grid(&conns_map);

    let middle_value = &grid[grid.len() / 2][grid[0].len() / 2];
    println!("Id exactly in the middle of the grid: {middle_value}");

    let (x, y) = find_2026(&grid);
    println!("Position of 2026: ( X: {x}, Y: {y} )");
}

fn find_2026(grid: &Vec<Vec<usize>>) -> (usize, usize) {
    #[derive(PartialEq, Eq, Debug)]
    struct Pos {
        x: usize,
        y: usize,
    }

    const CORRECT_1: Pos = Pos { x: 47, y: 30 };
    const CORRECT_2: Pos = Pos { x: 29, y: 59 };

    let find_xy = |id: usize| -> Pos {
        grid.iter()
            .enumerate()
            .find_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .find(|(_, n)| **n == id)
                    .map(|(x, _)| Pos { x, y })
            })
            .unwrap()
    };

    let swap = |pos: &mut Pos| {
        let temp = pos.x;
        pos.x = pos.y;
        pos.y = temp;
    };

    let mut pos2026 = find_xy(2026);
    let mut pos1 = find_xy(1);
    let mut pos2 = find_xy(2);

    if pos1.x.abs_diff(pos2.x) == CORRECT_1.y.abs_diff(CORRECT_2.y) {
        swap(&mut pos2026);
        swap(&mut pos1);
        swap(&mut pos2);
    }

    if pos1.x < pos2.x {
        pos2026.x = grid[0].len() - 1 - pos2026.x;
        pos1.x = grid[0].len() - 1 - pos1.x;
        pos2.x = grid[0].len() - 1 - pos2.x;
    }

    if pos1.y > pos2.y {
        pos2026.y = grid.len() - 1 - pos2026.y;
        pos1.y = grid.len() - 1 - pos1.y;
        pos2.y = grid.len() - 1 - pos2.y;
    }

    let diff_x = CORRECT_1.x - pos1.x;
    let diff_y = CORRECT_1.y - pos1.y;
    pos2026.x += diff_x;
    pos2026.y += diff_y;

    pos1.x += diff_x;
    pos1.y += diff_y;
    pos2.x += diff_x;
    pos2.y += diff_y;

    assert_eq!(CORRECT_1, pos1);
    assert_eq!(CORRECT_2, pos2);

    (pos2026.x, pos2026.y)
}

fn build_a_grid(conns_map: &HashMap<usize, Vec<usize>>) -> Vec<Vec<usize>> {
    let (&node, conns) = conns_map
        .iter()
        .find(|(_, conns)| conns.len() == 2)
        .unwrap();

    let (mut down, mut right) = {
        let mut iter = conns.iter().copied();
        (iter.next().unwrap(), iter.next().unwrap())
    };

    let mut grid = vec![vec![node]];

    loop {
        let last = grid[0].last().copied().unwrap();

        grid[0].push(right);

        let connections = &conns_map[&right];

        if connections.len() == 2 {
            break;
        }

        right = connections
            .iter()
            .copied()
            .find(|&n| last != n && conns_map[&n].len() < 4)
            .unwrap();
    }

    loop {
        let last = grid.last().unwrap()[0];

        grid.push(vec![down]);

        let connections = &conns_map[&down];

        if connections.len() == 2 {
            break;
        }

        down = connections
            .iter()
            .copied()
            .find(|&n| last != n && conns_map[&n].len() < 4)
            .unwrap();
    }

    let mut y = 1;

    while y < grid.len() {
        let mut x = 1;
        while x < grid[y - 1].len() {
            let conns1 = &conns_map[&grid[y][x - 1]];
            let conns2 = &conns_map[&grid[y - 1][x]];

            let other_common_neighbour = &grid[y - 1][x - 1];

            let id = conns1
                .iter()
                .copied()
                .find(|n| n != other_common_neighbour && conns2.contains(n))
                .unwrap();
            grid[y].push(id);

            x += 1;
        }
        y += 1;
    }

    grid
}
