use priority_queue::PriorityQueue;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
struct Node {
    up: Option<usize>,
    down: Option<usize>,
    left: Option<usize>,
    right: Option<usize>,
}

impl Node {
    fn update_dir(&mut self, dir: Direction, cost: usize) -> usize {
        let node = match dir {
            Direction::Up => &mut self.up,
            Direction::Down => &mut self.down,
            Direction::Left => &mut self.left,
            Direction::Right => &mut self.right,
        };

        let new_cost = node.map_or(cost, |c| c.min(cost));
        *node = Some(new_cost);

        new_cost
    }
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
struct Labirynth {
    upright: Option<usize>,
    upleft: Option<usize>,
    updown: Option<usize>,
    downleft: Option<usize>,
    downright: Option<usize>,
    leftright: Option<usize>,
}

impl Labirynth {
    fn possible_directions(&self, direction: Direction) -> Vec<(Direction, usize)> {
        use Direction::*;
        let mut possible_dirs = vec![];
        match direction {
            Up => {
                if let Some(cost) = self.upright {
                    possible_dirs.push((Right, cost));
                }
                if let Some(cost) = self.upleft {
                    possible_dirs.push((Left, cost));
                }
                if let Some(cost) = self.updown {
                    possible_dirs.push((Down, cost));
                }
            }
            Down => {
                if let Some(cost) = self.downright {
                    possible_dirs.push((Right, cost));
                }
                if let Some(cost) = self.downleft {
                    possible_dirs.push((Left, cost));
                }
                if let Some(cost) = self.updown {
                    possible_dirs.push((Up, cost));
                }
            }
            Left => {
                if let Some(cost) = self.upleft {
                    possible_dirs.push((Up, cost));
                }
                if let Some(cost) = self.downleft {
                    possible_dirs.push((Down, cost));
                }
                if let Some(cost) = self.leftright {
                    possible_dirs.push((Right, cost));
                }
            }
            Right => {
                if let Some(cost) = self.upright {
                    possible_dirs.push((Up, cost));
                }
                if let Some(cost) = self.downright {
                    possible_dirs.push((Down, cost));
                }
                if let Some(cost) = self.leftright {
                    possible_dirs.push((Left, cost));
                }
            }
        };
        possible_dirs
    }
}

#[derive(Debug, Copy, Clone, Hash, Eq, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn offset(&self, x: usize, y: usize, max_x: usize, max_y: usize) -> Option<(usize, usize)> {
        use Direction::*;
        match self {
            Up => y.checked_sub(1).map(|dy| (x, dy)),
            Down => (y < max_y).then_some((x, y + 1)),
            Left => x.checked_sub(1).map(|dx| (dx, y)),
            Right => (x < max_x).then_some((x + 1, y)),
        }
    }

    fn reverse(&self) -> Direction {
        use Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

fn parse_input(input: &str) -> HashMap<char, (Vec<Vec<char>>, Vec<Vec<bool>>)> {
    let mut rooms = HashMap::new();

    for room_info in input.trim().split("\n\n\n") {
        let mut iter = room_info.split("\n\n");
        if let Some(room) = iter
            .next()
            .and_then(|s| s.strip_circumfix("Room \"", "\":"))
            .and_then(|room| room.chars().next())
            && let Some(recursive) = iter
                .next()
                .map(|room| room.split('\n').map(|row| row.chars().collect()).collect())
            && let Some(mundane) = iter.next().map(|room| {
                room.split('\n')
                    .map(|row| row.chars().map(|x| x == '.').collect())
                    .collect()
            })
        {
            rooms.insert(room, (recursive, mundane));
        }
    }

    rooms
}

fn labirynths_from_mundane(grid: &Vec<Vec<bool>>) -> Vec<Vec<Labirynth>> {
    grid.iter()
        .map(|row| {
            row.iter()
                .map(|c| match c {
                    false => Labirynth::default(),
                    true => {
                        let [upleft, upright, updown, downleft, downright, leftright] =
                            [Some(0); _];

                        Labirynth {
                            upright,
                            upleft,
                            updown,
                            downleft,
                            downright,
                            leftright,
                        }
                    }
                })
                .collect()
        })
        .collect()
}

fn shortest_passes(grid: &Vec<Vec<Labirynth>>) -> Labirynth {
    use Direction::*;
    let (w, h) = (grid[0].len() - 1, grid.len() - 1);

    let [
        mut upright,
        mut upleft,
        mut updown,
        mut downleft,
        mut downright,
        mut leftright,
    ] = [None; _];

    // up (right, left, down)
    {
        let mut queue = PriorityQueue::new();
        let mut paths: Vec<Vec<_>> = (0..grid.len())
            .map(|_| (0..grid[0].len()).map(|_| Node::default()).collect())
            .collect();
        let mut locked = HashSet::new();

        queue.push(((w / 2, 0), Up), 0);

        while let Some((((x, y), direction), cost)) = queue.pop() {
            locked.insert(((x, y), direction));

            let possible_directions = grid[y][x].possible_directions(direction);

            let mut updated = false;

            if (x, y) == (0, h / 2) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Left)
                        .unwrap()
                        .1;
                upleft = Some(cost);
                updated = true;
            } else if (x, y) == (w, h / 2) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Right)
                        .unwrap()
                        .1;
                upright = Some(cost);
                updated = true;
            } else if (x, y) == (w / 2, h) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Down)
                        .unwrap()
                        .1;
                updown = Some(cost);
                updated = true;
            }

            if upleft.is_some() && upright.is_some() && updown.is_some() {
                break;
            }

            if updated {
                continue;
            }

            if let Some((dx, dy)) = direction.offset(x, y, w, h) {
                let reversed_dir = direction.reverse();
                if !locked.contains(&((dx, dy), reversed_dir)) {
                    let updated_cost = paths[dy][dx].update_dir(reversed_dir, cost + 1);

                    queue.push(((dx, dy), reversed_dir), updated_cost);
                }
            }

            for (next_dir, next_cost) in possible_directions {
                if !locked.contains(&((x, y), next_dir)) {
                    let updated_cost = paths[y][x].update_dir(next_dir, cost + next_cost);

                    queue.push(((x, y), next_dir), updated_cost);
                }
            }
        }
    }

    // down (left, right)
    {
        let mut queue = PriorityQueue::new();
        let mut paths: Vec<Vec<_>> = (0..grid.len())
            .map(|_| (0..grid[0].len()).map(|_| Node::default()).collect())
            .collect();
        let mut locked = HashSet::new();

        queue.push(((w / 2, h), Down), 0);

        while let Some((((x, y), direction), cost)) = queue.pop() {
            locked.insert(((x, y), direction));

            let possible_directions = grid[y][x].possible_directions(direction);

            let mut updated = false;

            if (x, y) == (0, h / 2) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Left)
                        .unwrap()
                        .1;
                downleft = Some(cost);
                updated = true;
            } else if (x, y) == (w, h / 2) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Right)
                        .unwrap()
                        .1;
                downright = Some(cost);
                updated = true;
            }

            if downleft.is_some() && downright.is_some() {
                break;
            }

            if updated {
                continue;
            };

            if let Some((dx, dy)) = direction.offset(x, y, w, h) {
                let reversed_dir = direction.reverse();
                if !locked.contains(&((dx, dy), reversed_dir)) {
                    let updated_cost = paths[dy][dx].update_dir(reversed_dir, cost + 1);

                    queue.push(((dx, dy), reversed_dir), updated_cost);
                }
            }

            for (next_dir, next_cost) in possible_directions {
                if !locked.contains(&((x, y), next_dir)) {
                    let updated_cost = paths[y][x].update_dir(next_dir, cost + next_cost);

                    queue.push(((x, y), next_dir), updated_cost);
                }
            }
        }
    }

    // left (right)
    {
        let mut queue = PriorityQueue::new();
        let mut paths: Vec<Vec<_>> = (0..grid.len())
            .map(|_| (0..grid[0].len()).map(|_| Node::default()).collect())
            .collect();
        let mut locked = HashSet::new();

        queue.push(((0, h / 2), Left), 0);

        while let Some((((x, y), direction), cost)) = queue.pop() {
            locked.insert(((x, y), direction));

            let possible_directions = grid[y][x].possible_directions(direction);

            if (x, y) == (w, h / 2) {
                let cost = cost
                    + possible_directions
                        .iter()
                        .find(|(dir, _cost)| dir == &Right)
                        .unwrap()
                        .1;
                leftright = Some(cost);
                // here i dont use any variable "updated" because it will break the loop regardless
            }

            if leftright.is_some() {
                break;
            }

            if let Some((dx, dy)) = direction.offset(x, y, w, h) {
                let reversed_dir = direction.reverse();
                if !locked.contains(&((dx, dy), reversed_dir)) {
                    let updated_cost = paths[dy][dx].update_dir(reversed_dir, cost + 1);

                    queue.push(((dx, dy), reversed_dir), updated_cost);
                }
            }

            for (next_dir, next_cost) in possible_directions {
                if !locked.contains(&((x, y), next_dir)) {
                    let updated_cost = paths[y][x].update_dir(next_dir, cost + next_cost);

                    queue.push(((x, y), next_dir), updated_cost);
                }
            }
        }
    }
    Labirynth {
        upright,
        upleft,
        updown,
        downleft,
        downright,
        leftright,
    }
}

fn shortest_path_and_recurse(
    n: u8,
    recursive_map: &Vec<Vec<char>>,
    rooms: &HashMap<char, (Vec<Vec<char>>, Vec<Vec<bool>>)>,
    visited: &mut HashMap<u8, HashMap<char, Labirynth>>,
) -> Labirynth {
    let mut labirynths = vec![];

    for row in recursive_map {
        let mut arr = vec![];
        for c in row {
            let labirynth = match visited.get(&n).and_then(|vis| vis.get(c)) {
                Some(&labirynth) => labirynth,
                None => {
                    let labirynth = match n {
                        0 => shortest_passes(&labirynths_from_mundane(&rooms[c].1)),
                        n => shortest_path_and_recurse(n - 1, &rooms[c].0, rooms, visited),
                    };
                    *visited.entry(n).or_default().entry(*c).or_default() = labirynth;
                    labirynth
                }
            };
            arr.push(labirynth);
        }
        labirynths.push(arr)
    }

    shortest_passes(&labirynths)
}

fn main() {
    let input = include_str!("../input");
    let rooms = parse_input(input);

    let recurse8_get_shortest =
        shortest_path_and_recurse(8, &rooms[&'T'].0, &rooms, &mut HashMap::new());
    println!(
        "shortest path to go from left to right after 8 recursive expansions: {}",
        recurse8_get_shortest.leftright.unwrap()
    );
}
