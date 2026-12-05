use problem::{solve_main, Problem};

use std::cmp;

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
    pub fn from_string_v1(s: &str) -> Self {
        let instructions: Vec<Instruction> = s.chars().map(|c| Instruction::from(c)).collect();
        Self{ instructions }
    }

    pub fn from_string_v2(input: &Vec<String>) -> Self {
        let mut instructions: Vec<Instruction> = Vec::new();

        for line in input {
            for c in line.chars() {
                instructions.push(Instruction::from(c));
            }
        }

        Self{ instructions }
    }

    fn slice_fits_pattern(&self, start: usize, end: usize) -> bool {
        let slice = &self.instructions[start..end];
        let mut owned_slice: Vec<Instruction> = slice.iter().map(|i| i.clone()).collect();
        let slice_len = slice.len();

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

        let mut segment_index = 0;
        'outer: loop {
            for subsection_index in 0..slice_len {
                let slice_instruction = &owned_slice[subsection_index];

                match self.instructions.get(segment_index + subsection_index) {
                    Some(compare_to) => {

                        if slice_instruction == &Instruction::Unknown {
                            owned_slice[subsection_index] = *compare_to;
                        }
                        else if compare_to != &Instruction::Unknown && *slice_instruction != *compare_to {
                            return false
                        }
                    },
                    None => break 'outer
                }
            }
            segment_index += slice_len;
        }
        return true
    }

    pub fn get_instruction_min(&self) -> usize {
        // If the barcode only has 1 instruction then the shortest possible pattern is 1
        if self.instructions.len() == 1 {
            return 1;
        }

        let mut shortest_answer: usize = self.instructions.len();

        for slice_end in 1..self.instructions.len() {
            if self.slice_fits_pattern(0, slice_end) {
                shortest_answer = cmp::min(shortest_answer, slice_end);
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
        let all_barcodes: Vec<Barcode> = input.iter().map(|line| Barcode::from_string_v1(line)).collect();
        let mut res = 0;
        all_barcodes.iter().for_each(|b| res += b.get_instruction_min());
        res
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        let barcode = Barcode::from_string_v2(input);
        barcode.get_instruction_min()
    }
}

fn main() {
    solve_main::<Day4>();
}
