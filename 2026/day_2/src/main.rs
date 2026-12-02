use problem::{solve_main, Problem};

use std::collections::HashMap;

struct Map {
    // roygbv = 012345
    current_position: usize,
    total_distance: usize,
}

impl Map {
    pub fn new() -> Self {
        Map{ current_position: 0, total_distance: 0 }
    }

    pub fn get_total_distance(&self) -> usize {
        self.total_distance
    }

    fn distance_to_point(&self, new_position: usize) -> usize {
        // The new position is ahead of us (e.g. we are moving from red to orange) and can just get a difference in positions
        if new_position > self.current_position {
            new_position - self.current_position
        }
        else if new_position == self.current_position {
            // If the waypoints are the same color then we move the max distance
            6
        }
        else {
            // If the new position is "behind" the current then we need to loop back around.
            // The distance moved is the integer value of the new position plus however much we need to move to reach the end of the
            // current roygbv segment
            (6 - self.current_position) + new_position
        }
    }

    fn color_code_to_num(c: &char) -> usize {
        // roygbv waypoints can be represented as nummbers from 0-5
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Got unsupported waypoint char '{}'", c),
        }
    }

    pub fn move_to_waypoint(&mut self, new_waypoint: char) {
        let pos_as_number = Map::color_code_to_num(&new_waypoint);
        let distance_moved = self.distance_to_point(pos_as_number);
        self.total_distance += distance_moved;
        self.current_position = pos_as_number;
    }

    pub fn get_farthest_possible(&mut self, waypoints: &HashMap<char, usize>, desired_waypoint: &char) -> usize {
        // We only want to add movement if the waypoint being checked is included in our waypoint map
        if let Some(color_count) = waypoints.get(desired_waypoint) {
            let desired_as_num = Map::color_code_to_num(desired_waypoint);
            
            if desired_as_num == self.current_position {
                // The desired waypoint is the same color as our current one, so we can just move the max distance per each occurrance of
                // that waypoint in the map
                color_count * 6
            }
            else {
                // We are checking a waypoint different than the current position, so move to that waypoint
                let move_to_point = self.distance_to_point(desired_as_num);
                self.current_position = desired_as_num;
                

                // Distance moved is (distance we moved to get to the new point) + (extra occurrances of the new point * 6)
                move_to_point + ((color_count - 1) * 6)
            }
        }
        else {
            0
        }
    }
}

struct Day2;

impl Problem for Day2 {
    type Input = Vec<String>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let mut map = Map::new();
        for instruction in input[0].chars() {
            map.move_to_waypoint(instruction);
        }
        map.get_total_distance()
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        let mut map = Map::new();

        let mut waypoint_counts: HashMap<char, usize> = HashMap::new();
        for instruction in input[0].chars() {
            *waypoint_counts.entry(instruction).or_default() += 1;
        }

        let mut farthest_possible_distance = 0;
        for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
            // The ordering that results in the farthest movement will be the starting position (red) followed by the color that would result in
            // the farthest movement, which is whatever color results in a wrap-around
            farthest_possible_distance += map.get_farthest_possible(&waypoint_counts, &c);
        }

        farthest_possible_distance
    }
}

fn main() {
    solve_main::<Day2>();
}
