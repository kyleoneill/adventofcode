use problem::{solve_main, Problem};

use std::{collections::HashMap, cmp};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Instruction {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl From<char> for Instruction {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Unknown,
            _ => panic!("Got invalid char for instruction"),
        }
    }
}

#[derive(Debug)]
struct Barcode {
    instructions: Vec<Instruction>
}

impl Barcode {
    // Using this instead of impl FromStr in case part two cares about leading and trailing ? marks, and different parsing would be required
    pub fn from_string(s: &str) -> Self {
        // Oh yeah we are writing some garbage
        // We want to make sure that something like `r???b?????v` becomes `r?b?v`, just a single replace here would result in `r??b???v`
        //let shortened = s.replace("??", "?").replace("??", "?").replace("??", "?").replace("??", "?").replace("??", "?").replace("??", "?");

        let instructions: Vec<Instruction> = s.chars().map(|c| Instruction::from(c)).collect();
        Self{ instructions }
    }

    fn slice_contains_illegible(s: &Vec<Instruction>) -> Option<usize> {
        for (index, val) in s.iter().enumerate() {
            if *val == Instruction::Unknown {
                return Some(index)
            }
        }
        None
    }

    fn explode_instruction(iterations: &mut Vec<Vec<Instruction>>, instructions: Vec<Instruction>) {
        if let Some(illegible_index) = Self::slice_contains_illegible(&instructions) {
            // We have a wildcard instruction, so generate 1 new instruction set for each possible value it could have
            let mut red = instructions.clone();
            red[illegible_index] = Instruction::Red;
            Self::explode_instruction(iterations, red);

            let mut orange = instructions.clone();
            orange[illegible_index] = Instruction::Orange;
            Self::explode_instruction(iterations, orange);

            let mut yellow = instructions.clone();
            yellow[illegible_index] = Instruction::Yellow;
            Self::explode_instruction(iterations, yellow);

            let mut green = instructions.clone();
            green[illegible_index] = Instruction::Green;
            Self::explode_instruction(iterations, green);

            let mut blue = instructions.clone();
            blue[illegible_index] = Instruction::Blue;
            Self::explode_instruction(iterations, blue);

            let mut violet = instructions.clone();
            violet[illegible_index] = Instruction::Violet;
            Self::explode_instruction(iterations, violet);
        }
        else {
            iterations.push(instructions);
        }
    }

    fn slice_fits_pattern(&self, start: usize, end: usize) -> bool {
        let slice = &self.instructions[start..end];
        let owned_slice: Vec<Instruction> = slice.iter().map(|i| i.clone()).collect();
        let slice_len = slice.len();

        let mut slice_iterations: Vec<Vec<Instruction>> = Vec::new();
        Self::explode_instruction(&mut slice_iterations, owned_slice);
        // `r?b?v`
        //   rrb?v
        //     rrbrv
        //     rrbov
        //     rrbyv
        //     rrbgv
        //     rrbbv
        //     rrbvv
        //   rob?v
        //     ...
        //   ryb?v
        //     ...
        //   rgb?v
        //     ...
        //   rbb?v
        //     ...
        //   rvb?v
        //     ...

        'outer: for instruction_iteration in slice_iterations {
            let mut segment_index = 0;
            'inner: loop {
                for subsection_index in 0..slice_len {
                    let slice_instruction = &instruction_iteration[subsection_index];

                    match self.instructions.get(segment_index + subsection_index) {
                        Some(compare_to) => {
                            // TODO: Have to account for slice_instruction being ? here, if it's in the slice then we need to loop with all possible iterations of the slice i think
                            if compare_to != &Instruction::Unknown && *slice_instruction != *compare_to {
                                continue 'outer
                            }
                        },
                        None => break 'inner
                    }
                }
                segment_index += slice_len;
            }
            return true
        }

        false
    }

    pub fn get_instruction_min(&self) -> usize {
        // If the barcode only has 1 instruction then the shortest possible pattern is 1
        if self.instructions.len() == 1 {
            return 1;
        }

        let mut shortest_answer: usize = self.instructions.len();

        // For each instruction in the barcode
        for (index, _instruction) in self.instructions.iter().enumerate() {
            if index + 1 >= self.instructions.len() {
                break
            }

            // Get increasingly larger slices of the barcode, and try to see if the current slice is a patten that matches the entire thing
            for slice_end in (index + 1)..self.instructions.len() {
                if self.slice_fits_pattern(index, slice_end) {
                    let slice_length = slice_end - index;
                    shortest_answer = cmp::min(shortest_answer, slice_length);
                }
            }
        }

        shortest_answer
    }
}

struct Day4;

impl Problem for Day4 {
    type Input = Vec<String>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let all_barcodes: Vec<Barcode> = input.iter().map(|line| Barcode::from_string(line)).collect();
        let mut res = 0;
        all_barcodes.iter().for_each(|b| res += b.get_instruction_min());
        res
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        0
    }
}

fn main() {
    solve_main::<Day4>();
}
