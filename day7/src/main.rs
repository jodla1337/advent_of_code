use std::{collections::HashMap, error::Error};

#[derive(Debug)]
enum Clue {
    Between(String, String),
    From(i32, i32, String),
    At(i32, i32),
}

impl TryFrom<&str> for Clue {
    type Error = String;

    fn try_from(clue: &str) -> Result<Self, Self::Error> {
        use Clue::*;
        let error = || format!("invalid clue: {clue}");

        if let Some(is_at) = clue.strip_prefix("is at ") {
            let (x, y) = is_at.split_once(',').ok_or(error())?;
            Ok(At(
                x.parse().map_err(|_| error())?,
                y.parse().map_err(|_| error())?,
            ))
        } else if let Some(between) = clue.strip_prefix("is between ") {
            let (loc1, loc2) = between.split_once(" and ").ok_or(error())?;

            Ok(Between(loc1.to_string(), loc2.to_string()))
        } else if let Some(is_from) = clue.strip_prefix("is ") {
            let (offset, other_location) = is_from.split_once(" from ").ok_or(error())?;

            let (dx, dy) = offset.split_once(',').ok_or(error())?;
            let [dx, dy] = [dx, dy].map(|d| d.trim_prefix('+').parse::<i32>().map_err(|_| error()));
            let (dx, dy) = (dx?, dy?);

            Ok(From(dx, dy, other_location.to_string()))
        } else {
            Err(error().into())
        }
    }
}

fn main() {
    let input = include_str!("../input").trim().split('\n');

    let mut clues: Vec<(String, Clue)> = input
        .map(|c| c.split_once(' ').unwrap())
        .filter_map(|(location, clue)| {
            Clue::try_from(clue)
                .map(|clue| (location.to_owned(), clue))
                .ok()
        })
        .collect();

    let shovel_pos = get_pos("SHOVEL", &clues).unwrap();

    println!(
        "SHOVEL is located at: (x: {}, y: {})",
        shovel_pos.0, shovel_pos.1
    );

    // let x_pos = get_pos("X", &clues).unwrap();
    //
    // println!("X is located at: (x: {}, y: {})", x_pos.0, x_pos.1);
}

fn get_pos(location: &str, clues: &Vec<(String, Clue)>) -> Result<(i32, i32), Box<dyn Error>> {
    let error = |loc, clue| format!("Invalid clue: {}, {:?}", loc, clue);

    let mut iter = clues
        .iter()
        .filter_map(|(loc, clue)| (loc == location).then_some(clue));

    match iter.next() {
        Some(clue) => match clue {
            Clue::Between(loc1, loc2) => {
                let (x1, y1) = get_pos(&loc1, clues)?;
                let (x2, y2) = get_pos(&loc2, clues)?;
                Ok(((x1 + x2) / 2, (y1 + y2) / 2))
            }
            Clue::From(dx, dy, other_loc) => {
                let (other_x, other_y) = get_pos(&other_loc, clues)?;
                Ok((other_x + dx, other_y + dy))
            }
            Clue::At(x, y) => Ok((*x, *y)),
        },
        None => {
            let mut clues_about = clues.iter().filter_map(|(loc, clue)| {
                let is_about = match clue {
                    Clue::Between(loc1, loc2) if loc1 == location || loc2 == location => true,
                    Clue::From(_, _, loc) if loc == location => true,
                    _ => false,
                };
                is_about.then_some((loc.clone(), clue))
            });

            // println!("{:?}", clues_about.next());
            println!("Searching clues for {location}");

            match clues_about.next() {
                Some((other_loc, clue)) => {
                    // removing checked clue
                    println!("Found a clue: {other_loc} {clue:?}");

                    match clue {
                        Clue::Between(loc1, loc2) => {
                            let (other_x, other_y) = get_pos(
                                if loc1 == location {
                                    loc2
                                } else if loc2 == location {
                                    loc1
                                } else {
                                    return Err(error(other_loc, clue).into());
                                },
                                clues,
                            )?;
                            let (between_x, between_y) = get_pos(&other_loc, clues)?;

                            Ok((2 * between_x - other_x, 2 * between_y - other_y))
                        }
                        Clue::From(dx, dy, _) => {
                            let (other_x, other_y) = get_pos(&other_loc, clues)?;

                            Ok((other_x - dx, other_y - dy))
                        }
                        Clue::At(_, _) => unreachable!(),
                    }
                }
                None => Err(format!("Missing clues for {location}").into()),
            }
        }
    }
}
