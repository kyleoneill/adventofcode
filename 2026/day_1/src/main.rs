use problem::{solve_main, Problem};

use std::collections::hash_map::HashMap;

enum SortBy {
    MostCommon,
    LeastCommon,
}

fn sort_ids(input: &Vec<usize>, sort_by: SortBy) -> Vec<(usize, usize)> {
        let mut ids: HashMap<usize, usize> = HashMap::new();
        for id in input {
            if let Some(id_count) = ids.get_mut(id) {
                *id_count += 1;
            }
            else {
                ids.insert(*id, 1);
            }
        }

        let mut sorted: Vec<(usize, usize)> = ids.drain().collect();
        match sort_by {
            SortBy::MostCommon => sorted.sort_by(|a, b| b.1.cmp(&a.1)),
            SortBy::LeastCommon => sorted.sort_by_key(|a| a.1),
        }
        sorted
}

struct Day1;

impl Problem for Day1 {
    type Input = Vec<usize>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let sorted = sort_ids(input, SortBy::MostCommon);
        sorted[0].0 * sorted[1].0 * sorted[2].0
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        let sorted = sort_ids(input, SortBy::LeastCommon);
        sorted[0].0 * sorted[1].0 * sorted[2].0
    }
}

fn main() {
    solve_main::<Day1>();
}
