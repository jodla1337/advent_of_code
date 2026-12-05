use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
enum Button {
    Number(u32),
    Multiply(u32),
    Divide(u32),
    Transform(u32, u32),
    Octal,
    Bksp,
}

impl TryFrom<&str> for Button {
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        use Button::*;

        let inside_parens = s
            .strip_suffix(']')
            .and_then(|s| s.strip_prefix('['))
            .ok_or(s.to_string())?;

        println!("{inside_parens:?}");
        match inside_parens {
            "oct" => Ok(Octal),
            "bksp" => Ok(Bksp),
            x if x.contains("->") => {
                let mut numbers = x.split("->");

                if let (Some(from), Some(to)) = (
                    numbers.next().and_then(|v| v.parse().ok()),
                    numbers.next().and_then(|v| v.parse().ok()),
                ) && numbers.next().is_none()
                {
                    Ok(Transform(from, to))
                } else {
                    Err(s.to_string())
                }
            }
            x => {
                if let Some(number) = x.strip_prefix('*').and_then(|v| v.parse().ok()) {
                    Ok(Multiply(number))
                } else if let Some(number) = x.strip_prefix('/').and_then(|v| v.parse().ok()) {
                    Ok(Divide(number))
                } else if let Ok(number) = x.parse() {
                    Ok(Number(number))
                } else {
                    Err(s.to_string())
                }
            }
        }
    }
}

impl Button {
    fn transform(&self, number: u32) -> u32 {
        use Button::*;
        match self {
            Number(num) => number * 10 + num,
            Multiply(multiplier) => number * multiplier,
            Divide(divisor) => number / divisor,
            Transform(from, to) => {
                let mut input = number;
                let mut output = 0;
                let mut tens = 1;
                loop {
                    if input % 10 == *from {
                        output += to * tens;
                    } else {
                        output += input % 10 * tens;
                    }
                    input /= 10;
                    tens *= 10;
                    if input <= 0 {
                        break output;
                    }
                }
            }
            Octal => {
                let mut input = number;
                let mut octal = 0;
                let mut tens = 1;

                while input != 0 {
                    octal += input % 8 * tens;
                    input /= 8;
                    tens *= 10;
                }

                octal
            }
            Bksp => number / 10,
        }
    }
}

fn main() {
    let buttons: Vec<Button> = include_str!("../input")
        .trim()
        .split_whitespace()
        .map(|button_str| button_str.try_into().expect("invalid button"))
        .collect();

    // part one
    let mut number_variations = HashSet::<u32>::new();
    for b1 in &buttons {
        let num1 = b1.transform(0);
        number_variations.insert(num1);
        for b2 in &buttons {
            let num2 = b2.transform(num1);
            number_variations.insert(num2);
            for b3 in &buttons {
                let num3 = b3.transform(num2);
                number_variations.insert(num3);
            }
        }
    }

    println!(
        "Sum of all distinct numbers obtainable by pressing at most 3 buttons: {}",
        number_variations.iter().sum::<u32>()
    );

    // part two
    let mut number_variations = HashSet::<u32>::new();
    let mut to_check = vec![0];

    while let Some(number) = to_check.pop() {
        for button in &buttons {
            let output = button.transform(number);
            if output / 10000 > 0 || number_variations.contains(&output) {
                continue;
            };

            number_variations.insert(output);
            to_check.push(output);
        }
    }
    println!(
        "Sum of all distinct possible numbers obtainable if the screen is limited to 4 digits: {}",
        number_variations.iter().sum::<u32>()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number() {
        let mut number = Button::Number(3).transform(0);
        assert_eq!(3, number);
        number = Button::Number(4).transform(number);
        assert_eq!(34, number);
    }

    #[test]
    fn multiply() {
        assert_eq!(0, Button::Multiply(11).transform(0));
        assert_eq!(1353, Button::Multiply(11).transform(123));
    }

    #[test]
    fn divide() {
        let mut number = Button::Divide(7).transform(118);
        assert_eq!(16, number);
        number = Button::Divide(7).transform(number);
        assert_eq!(2, number);
    }

    #[test]
    fn transform() {
        assert_eq!(808, Button::Transform(1, 8).transform(101));
        assert_eq!(8, Button::Transform(0, 8).transform(0));
    }

    #[test]
    fn octal() {
        let mut number = 123;
        number = Button::Octal.transform(number);
        assert_eq!(173, number);
        number = Button::Octal.transform(number);
        assert_eq!(255, number);
    }

    #[test]
    fn bksp() {
        let mut number = 26;
        number = Button::Bksp.transform(number);
        assert_eq!(2, number);
        number = Button::Bksp.transform(number);
        assert_eq!(0, number);
    }
}
