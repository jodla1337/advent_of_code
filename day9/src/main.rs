#[derive(Debug, Clone, Copy)]
enum Dir {
    Left,
    Right,
    Up,
    Down,
}

use Dir::*;

impl Dir {
    fn offset(&self, x: usize, y: usize) -> (usize, usize) {
        match self {
            Dir::Left => (x - 1, y),
            Dir::Right => (x + 1, y),
            Dir::Up => (x, y - 1),
            Dir::Down => (x, y + 1),
        }
    }

    fn cell_by_dir<T: Copy>(&self, x: usize, y: usize, grid: &Vec<Vec<T>>) -> Option<T> {
        let xy = match self {
            Left => x.checked_sub(1).map(|x| (x, y)),
            Right => Some((x + 1, y)),
            Up => y.checked_sub(1).map(|y| (x, y)),
            Down => Some((x, y + 1)),
        };

        xy.and_then(|(x, y)| grid.get(y).and_then(|grid| grid.get(x).copied()))
    }

    fn acceptable_joint(&self, c: char) -> bool {
        match self {
            Left => ['F', '-', 'L'].contains(&c),
            Right => ['J', '-', '7'].contains(&c),
            Up => ['F', '7', '|'].contains(&c),
            Down => ['J', 'L', '|'].contains(&c),
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Left => Right,
            Right => Left,
            Up => Down,
            Down => Up,
        }
    }
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .split('\n')
        .map(|x| x.chars().collect())
        .collect()
}

fn joint_from_dir_pair(dirs: (Dir, Dir)) -> char {
    match dirs {
        (Up, Down) | (Down, Up) => '|',
        (Left, Right) | (Right, Left) => '-',
        (Left, Up) | (Up, Left) => 'J',
        (Right, Up) | (Up, Right) => 'L',
        (Left, Down) | (Down, Left) => '7',
        (Right, Down) | (Down, Right) => 'F',
        _ => panic!("invalid dir pair"),
    }
}

fn deduce_joint(grid: &Vec<Vec<char>>, x: usize, y: usize) -> Option<char> {
    let mut connections = vec![];
    let mut joint_connections = vec![];

    for dir in [Left, Right, Up, Down].into_iter() {
        match dir.cell_by_dir(x, y, grid) {
            Some('.') => connections.push(dir),
            Some(c) => {
                if dir.acceptable_joint(c) {
                    connections.push(dir);
                    joint_connections.push(dir);
                }
            }
            None => {}
        };
    }

    if joint_connections.len() == 2 {
        Some(joint_from_dir_pair((
            joint_connections[0],
            joint_connections[1],
        )))
    } else if connections.len() == 2 {
        Some(joint_from_dir_pair((connections[0], connections[1])))
    } else {
        None
    }
}

fn fix_connections(grid: &mut Vec<Vec<char>>) {
    let mut changed = true;
    let (height, width) = (grid.len(), grid[0].len());
    while changed {
        changed = false;

        for y in 0..height {
            for x in 0..width {
                if grid[y][x] != '.' {
                    continue;
                };

                if let Some(joint) = deduce_joint(grid, x, y) {
                    changed = true;

                    grid[y][x] = joint;
                }
            }
        }
    }
}

fn calculate_print_time(grid: &Vec<Vec<char>>) -> usize {
    let mut time = 0;

    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let base_time = match cell {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => continue,
            };

            time += base_time * (1 + y + x * 1000);
        }
    }

    time
}

fn possible_directions(cell: char) -> impl Iterator<Item = Dir> {
    match cell {
        '|' => vec![Up, Down].into_iter(),
        '-' => vec![Left, Right].into_iter(),
        'F' => vec![Down, Right].into_iter(),
        '7' => vec![Down, Left].into_iter(),
        'L' => vec![Up, Right].into_iter(),
        'J' => vec![Up, Left].into_iter(),
        '.' => vec![Up, Down, Left, Right].into_iter(),
        _ => panic!(),
    }
}

fn fix_the_grid(grid: &mut Vec<Vec<char>>) -> bool {
    let mut visited: Vec<Vec<bool>> = grid
        .iter()
        .map(|row| row.iter().map(|&cell| cell == '#').collect())
        .collect();

    fn recurse(
        grid: &mut Vec<Vec<char>>,
        visited: &mut Vec<Vec<bool>>,
        x: usize,
        y: usize,
        last_dir: Dir,
        i: usize,
    ) -> bool {
        visited[y][x] = true;

        let cell = grid[y][x];
        let possible_dirs: Vec<Dir> = possible_directions(cell)
            .filter(|dir| {
                dir.cell_by_dir(x, y, visited)
                    .is_some_and(|visited| !visited)
                    && dir
                        .cell_by_dir(x, y, grid)
                        .map(|next_cell| next_cell == '.' || dir.acceptable_joint(next_cell))
                        .is_some_and(|x| x)
            })
            .collect();

        if possible_dirs.is_empty() {
            let is_filled = !visited.iter().flatten().any(|x| !x);
            if !is_filled {
                visited[y][x] = false;
            }
            return is_filled;
        }

        for dir in possible_dirs {
            let (dx, dy) = dir.offset(x, y);

            if cell == '.' {
                grid[y][x] = joint_from_dir_pair((last_dir, dir));
            }

            if recurse(grid, visited, dx, dy, dir.opposite(), i + 1) {
                return true;
            }

            if cell == '.' {
                grid[y][x] = '.';
            }
        }

        visited[y][x] = false;
        false
    }

    // finds the coordinates of the first joint
    if let Some((x, y)) = grid.iter().enumerate().find_map(|(y, row)| {
        row.iter().enumerate().find_map(|(x, cell)| {
            ['|', '-', '7', 'J', 'F', 'L']
                .contains(cell)
                .then_some((x, y))
        })
    }) {
        // last dir doesnt matter since my cell is a joint anyway so i put "Left" there
        recurse(grid, &mut visited, x, y, Left, 1)
    } else {
        false
    }
}

fn main() {
    let mut grid = parse_input(include_str!("../input"));
    fix_connections(&mut grid);
    let fixed = fix_the_grid(&mut grid);

    println!("{fixed}");
    let print_time = calculate_print_time(&grid);

    println!("Time to print the fixed grid: {print_time}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        let mut grid = parse_input(
            "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J",
        );
        fix_connections(&mut grid);

        let print_time = calculate_print_time(&grid);
        assert_eq!(1853455, print_time);

        let _fixed = fix_the_grid(&mut grid);
        let print_time = calculate_print_time(&grid);
        assert_eq!(2663193, print_time);
    }
}
