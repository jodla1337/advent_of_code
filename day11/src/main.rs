use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
};

#[derive(Debug)]
struct Condition {
    ordering: Ordering,
    value: i64,
}

impl Condition {
    fn occurs(&self, acc: i64) -> bool {
        acc.cmp(&self.value) == self.ordering
    }
}

#[derive(Debug)]
enum Calculation {
    Add(i64),
    Subtract(i64),
}

#[derive(Debug)]
struct Operation {
    condition: Option<Condition>,
    calculation: Calculation,
}

enum Solution {
    One(i64),
    Two(i64, i64),
    None,
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition
            && !condition.occurs(acc)
        {
            return acc;
        };

        match &self.calculation {
            Calculation::Add(value) => acc + value,
            Calculation::Subtract(value) => value - acc,
        }
    }

    fn solve_for_acc(&self, result: i64) -> Solution {
        let acc = match self.calculation {
            Calculation::Add(value) => result - value,
            Calculation::Subtract(value) => value - result,
        };
        match &self.condition {
            Some(condition) => match (!condition.occurs(result), condition.occurs(acc)) {
                (true, true) => Solution::Two(result, acc),
                (false, true) => Solution::One(acc),
                (true, false) => Solution::One(result),
                (false, false) => Solution::None,
            },
            None => Solution::One(acc),
        }
    }
}

fn parse_input(input: &str) -> Vec<Operation> {
    input
        .trim()
        .split('\n')
        .filter_map(|line| line.strip_prefix("acc = "))
        .map(|line| {
            let (calculation, condition) = match line.split_once(" if ") {
                Some((calc, cond)) => (calc, Some(cond)),
                None => (line, None),
            };

            let condition = condition.map(|s| {
                if let Some((_, value)) = s.split_once(" < ") {
                    Condition {
                        ordering: Ordering::Less,
                        value: value.parse().expect("not a valid number in comparison"),
                    }
                } else if let Some((_, value)) = s.split_once(" > ") {
                    Condition {
                        ordering: Ordering::Greater,
                        value: value.parse().expect("not a valid number in comparison"),
                    }
                } else {
                    panic!("invalid input")
                }
            });

            let calculation = calculation
                .strip_prefix("acc + ")
                .map(|v| Calculation::Add(v.parse().expect("invalid number in the calculation")))
                .or(calculation.strip_suffix(" - acc").map(|v| {
                    Calculation::Subtract(v.parse().expect("invalid number in the calculation"))
                }))
                .expect("invalid calculation");

            Operation {
                condition,
                calculation,
            }
        })
        .collect()
}

fn apply_operations(operations: &[Operation], acc: i64) -> i64 {
    operations
        .iter()
        .fold(acc, |acc, operation| operation.apply(acc))
}

// its too slow
#[allow(dead_code)]
fn possible_inputs_for_result(operations: &[Operation], result: i64) -> HashSet<i64> {
    let mut visited = HashMap::new();

    fn recurr(
        operations: &[Operation],
        result: i64,
        idx: usize,
        visited: &mut HashMap<usize, HashSet<i64>>,
    ) -> HashSet<i64> {
        if !visited.entry(idx).or_default().insert(result) {
            return HashSet::new();
        }

        let solution = operations[idx].solve_for_acc(result);

        if idx > 0 {
            match solution {
                Solution::One(acc) => {
                    possible_inputs_for_result(&operations[..operations.len() - 1], acc)
                }
                Solution::Two(acc1, acc2) => {
                    &possible_inputs_for_result(&operations[..operations.len() - 1], acc1)
                        | &possible_inputs_for_result(&operations[..operations.len() - 1], acc2)
                }
                Solution::None => HashSet::new(),
            }
        } else {
            match solution {
                Solution::One(acc) => HashSet::from([acc]),
                Solution::Two(acc1, acc2) => HashSet::from([acc1, acc2]),
                Solution::None => HashSet::new(),
            }
        }
    }

    recurr(operations, result, operations.len() - 1, &mut visited)
}

fn main() {
    let operations = parse_input(include_str!("../input"));

    let location_id = apply_operations(&operations, 2026);
    println!("2026 is located at {location_id}");

    // not good enough for part 2
    // let location_ids = possible_inputs_for_result(&operations, 2026);
    // println!(
    //     "2026 might be located at {}.",
    //     location_ids
    //         .iter()
    //         .map(|x| x.to_string())
    //         .reduce(|acc, v| acc + " or " + &v)
    //         .unwrap_or_default()
    // );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part_two() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        let operations = parse_input(input);

        let possible = possible_inputs_for_result(&operations, 2026);

        assert_eq!(
            HashSet::from([
                412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449,
                450, 455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489,
                490, 495, 496, 497, 498, 503, 504, 507
            ]),
            possible
        );
    }
}
