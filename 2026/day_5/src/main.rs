use std::collections::HashSet;

use problem::{solve_main, Problem};

#[derive(Debug)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Transform((usize, usize)),
    Octal,
    Backspace,
}

impl Button {
    pub fn from_segment(segment: &str) -> Button {
        let trimmed = &segment[1..segment.len() - 1];
        if trimmed.len() == 1 {
            Button::Number(trimmed.parse().unwrap())
        }
        else if trimmed.contains("*") {
            Button::Multiply(trimmed[1..].parse().unwrap())
        }
        else if trimmed.contains("/") {
            Button::Divide(trimmed[1..].parse().unwrap())
        }
        else if trimmed.contains("->") {
            // Numbers can only be one digit
            let first_num = trimmed[0..1].parse().unwrap();
            let second_num = trimmed[3..4].parse().unwrap();
            Button::Transform((first_num, second_num))
        }
        else if trimmed == "oct" {
            Button::Octal
        }
        else if trimmed == "bksp" {
            Button::Backspace
        }
        else {
            panic!("Got unsupported button type when parsing input")
        }
    }

    fn press_button(&self, input: usize) -> usize {
        if input == 0 {
            match self {
                Button::Number(num) => *num,
                Button::Transform((left, right)) => {
                    if *left == 0 {
                        *right
                    }
                    else {
                        input
                    }
                }
                // The rest of the buttons do nothing if the number is 0
                _ => input
            }
        }
        else {
            match self {
                Button::Number(num) => {
                    let accm = input * 10;
                    accm + num
                },
                Button::Multiply(num) => input * num,
                Button::Divide(num) => input / num,
                Button::Transform((left, right)) => {
                    let mut accm = 0;
                    let str_num = input.to_string();
                    for c in str_num.chars() {
                        let mut digit = c.to_digit(10).unwrap() as usize;
                        if digit == *left {
                            digit = *right;
                        }
                        accm *= 10;
                        accm += digit;
                    }
                    accm
                },
                Button::Octal => {
                    let octal_number = format!("{:o}", input);
                    octal_number.parse().unwrap()
                },
                Button::Backspace => input / 10,
            }
        }
    }
}

#[derive(Debug)]
struct Microwave {
    buttons: Vec<Button>
}

impl Microwave {
    pub fn from_input(input: String) -> Self {
        let mut buttons: Vec<Button> = Vec::new();

        for segment in input.split_whitespace() {
            buttons.push(Button::from_segment(segment));
        }

        Self{ buttons }
    }

    pub fn get_unique_values_from_button_presses(&self, possible_outcomes: &mut HashSet<usize>) -> bool {
        let mut results: HashSet<usize> = HashSet::new();

        let mut made_change = false;

        for input in possible_outcomes.iter() {
            for button in self.buttons.iter() {
                let res = button.press_button(*input);
                if res < 10_000 {
                    let did_insert = results.insert(res);

                    // Check if we actually made a change in our graph of outcomes
                    if !made_change && did_insert && !possible_outcomes.contains(&res) {
                        made_change = true;
                    }
                }
            }
        }

        possible_outcomes.extend(results);
        made_change
    }
}

struct Day5;

impl Problem for Day5 {
    type Input = Vec<String>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let microwave = Microwave::from_input(input[0].clone());
        let mut possible_outcomes: HashSet<usize> = HashSet::new();
        possible_outcomes.insert(0);

        for _ in 0..3 {
            microwave.get_unique_values_from_button_presses(&mut possible_outcomes);
        }

        possible_outcomes.iter().sum()
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        let microwave = Microwave::from_input(input[0].clone());
        let mut possible_outcomes: HashSet<usize> = HashSet::new();
        possible_outcomes.insert(0);

        loop {
            // Repeatedly try to try button press combinations until we run out of new outcomes
            if !microwave.get_unique_values_from_button_presses(&mut possible_outcomes) {
                break;
            }
        }

        possible_outcomes.iter().sum()
    }
}

fn main() {
    solve_main::<Day5>();
}
