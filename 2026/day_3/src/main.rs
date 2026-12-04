use problem::{solve_main, Problem};

use std::collections::HashMap;

#[derive(Hash, Debug, PartialEq, Eq)]
struct Coord {
    x: usize,
    y: usize,
}

impl Coord {
    pub fn new(x: usize, y: usize) -> Self {
        Self{ x, y }
    }
}

#[derive(Debug)]
struct ForestMap {
    width: usize,
    height: usize,
    map: HashMap<Coord, bool>,
}
impl ForestMap {
    pub fn new(input: &Vec<String>) -> Self {
        let width = input[0].chars().count();
        let height = input.len();
        let mut map = HashMap::new();

        for (y, row) in input.iter().enumerate() {
            for (x, plot) in row.chars().enumerate() {
                if plot == '#' {
                    map.insert(Coord::new(x, y), true);
                }
            }
        }
        Self { width, height, map }
    }

    pub fn get_map(&self) -> &HashMap<Coord, bool> {
        &self.map
    }

    pub fn get_height(&self) -> usize {
        self.height
    }

    pub fn get_width(&self) -> usize {
        self.width
    }
}

struct Day3;

impl Problem for Day3 {
    type Input = Vec<String>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let map = ForestMap::new(input);
        let mut found_squares = 0;
        
        // Iter through all trees
        for current_tree_coord in map.get_map().keys() {
            // Treat the current tree as the top left corner of a square, iterate through the rest of the row and treat each x coord as the top right corner of the square
            let next = current_tree_coord.x + 1;
            if next >= map.get_width() {
                // Not enough space for the theoretical top right corner, continue to the next tree
                continue;
            }
            for x in next..(map.get_width()) {
                // current_tree.x is top left, x is top right. Check if a valid square exists where this is true
                let bottom_y = current_tree_coord.y + (x - current_tree_coord.x);

                // All four corners of the current theoretical square, the square exists if the map has an entry for each of these
                let top_right = Coord::new(x, current_tree_coord.y);
                let bottom_left = Coord::new(current_tree_coord.x, bottom_y);
                let bottom_right = Coord::new(x, bottom_y);

                // We don't need to check for the top left point as we already know it exists
                let tree_map = map.get_map();
                if tree_map.contains_key(&top_right) && tree_map.contains_key(&bottom_left) && tree_map.contains_key(&bottom_right) {
                    found_squares += 1;
                }
            }
        }
        found_squares
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        0
    }
}

fn main() {
    solve_main::<Day3>();
}
