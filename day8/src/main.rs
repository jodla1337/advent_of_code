fn parse_input(input: &str) -> Option<(String, usize, usize)> {
    let mut iter = input.split('\n');

    let seed = iter
        .next()
        .and_then(|line| line.strip_prefix("Seed: "))?
        .to_owned();
    let start = iter
        .next()
        .and_then(|line| line.strip_prefix("Password start: "))
        .and_then(|s| s.parse().ok())
        .and_then(|start| (start > 0).then_some(start))?;
    let len = iter
        .next()
        .and_then(|line| line.strip_prefix("Password length: "))
        .and_then(|s| s.parse().ok())?;

    Some((seed, start, len))
}

fn get_password(seed: &str, start: usize, len: usize) -> String {
    let start = start - 1;
    (start..(start + len))
        .map(|i| get_char(i, seed.as_bytes()) as char)
        .collect()
}

fn get_char(pos: usize, seed: &[u8]) -> u8 {
    if pos < seed.len() {
        return seed[pos];
    };

    // it works because it calculates on which iteration
    // was the char at "pos" created. n represents this
    let mut n = 0;
    let mut sum = seed.len() - 1;
    while sum < pos {
        n += 1;
        sum += n;
    }

    // i know that char at "pos" was created on nth iteration.
    // because we index from 0, i start by taking the index of
    // the first char used that iteration (n-1). then, i offset that
    // value by sum - pos because since sum represents the last value
    // in the "bracket", sum - pos represents the reverse index of that
    // bracket.
    get_char(n - 1 + sum - pos, seed)
}

fn main() {
    let (seed, start, len) = parse_input(include_str!("../input")).expect("invalid input");

    let password = get_password(&seed, start, len);
    println!("PART ONE: password is {password}");

    let password = get_password(&seed, start + 100_000_000_000_000, len);
    println!("PART TWO: password is {password}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        let (seed, start, len) =
            parse_input("Seed: abcde\nPassword start: 60\nPassword length: 8").unwrap();
        let password = get_password(&seed, start, len);

        assert_eq!("dceacbed", password);

        let password = get_password(&seed, start + 1_000_000_000_000_00, len);

        assert_eq!("edebcaac", password);
    }
}
