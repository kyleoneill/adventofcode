use std::collections::HashMap;

use problem::{solve_main, Problem};

#[derive(Debug, Clone)]
enum ItemType {
    Weapon,
    Armor,
    Ring,
}

#[derive(Debug, Clone)]
struct Item {
    item_type: ItemType,
    damage: usize,
    armor: usize,
    name: String,
}

#[derive(Debug)]
struct Boss {
    hit_points: usize,
    damage: usize,
    armor: usize,
}

impl Boss {
    fn from_input(input: &Vec<String>) -> Self {
        let mut hit_points = 0;
        let mut damage = 0;
        let mut armor = 0;
        for line in input {
            let split: Vec<&str> = line.split_whitespace().collect();
            match split[0] {
                "Hit" => { hit_points = split[2].parse().unwrap() },
                "Damage:" => { damage = split[1].parse().unwrap() },
                "Armor:" => { armor = split[1].parse().unwrap() },
                _ => panic!("Got an invalid token when parsing input")
            }
        }
        Self { hit_points, damage, armor }
    }
}

#[derive(Debug)]
struct Player {
    hit_points: usize,
    damage: usize,
    armor: usize,
    weapon: Option<Item>,
    armor_item: Option<Item>,
    ring_one: Option<Item>,
    ring_two: Option<Item>,
}

impl Player {
    fn new() -> Self {
        Self { hit_points: 100, damage: 0, armor: 0, weapon: None, armor_item: None, ring_one: None, ring_two: None }
    }

    fn damage_to_boss_per_turn(&self, boss: &Boss) -> usize {
        let damage_done = match &self.weapon {
            Some(weapon) => self.damage + weapon.damage,
            None => self.damage
        };
        match damage_done.checked_sub(boss.armor) {
            Some(dmg) => dmg.max(1),
            None => 1
        }
    }
    fn damage_from_boss_per_turn(&self, boss: &Boss) -> usize {
        let armor = match &self.armor_item {
            Some(armor_item) => self.armor + armor_item.armor,
            None => self.armor
        };
        match boss.damage.checked_sub(armor) {
            Some(dmg) => dmg.max(1),
            None => 1
        }
    }
    fn turns_to_kill_boss(&self, boss: &Boss) -> usize {
        let dmg_per_turn = self.damage_to_boss_per_turn(boss);
        boss.hit_points.div_ceil(dmg_per_turn)
    }
    fn turns_to_die_to_boss(&self, boss: &Boss) -> usize {
        let boss_dmg_per_turn = self.damage_from_boss_per_turn(boss);
        // +1 because the player attacks first, so they win if the player and boss would both die on the same turn
        self.hit_points.div_ceil(boss_dmg_per_turn) + 1
    }
    fn player_beats_boss(&self, boss: &Boss) -> bool {
        let time_to_kill_boss = self.turns_to_kill_boss(boss);
        let time_to_die = self.turns_to_die_to_boss(boss);
        time_to_kill_boss < time_to_die
    }
    fn cheapest_way_kill_boss(&mut self, boss: &Boss, shop: &Shop) -> usize {
        let mut current_cost = 0;

        // We must buy one weapon
        let cheapest_weapon = shop.weapons.get(&8).unwrap();
        self.weapon = Some(cheapest_weapon.clone());
        current_cost += 8;

        loop {
            if self.player_beats_boss(boss) {
                return current_cost
            }
            else {
                // increase the cost by buying something
                todo!()
            }
        }
    }
}

#[derive(Debug)]
struct Shop {
    weapons: HashMap<usize, Item>,
    armor: HashMap<usize, Item>,
    rings: HashMap<usize, Item>,
}

impl Shop {
    fn create_shop() -> Self {
        let mut weapons = HashMap::new();
        weapons.insert(8, Item{ item_type: ItemType::Weapon, damage: 4, armor: 0, name: "Dagger".to_owned() });
        weapons.insert(10, Item{ item_type: ItemType::Weapon, damage: 5, armor: 0, name: "Shortsword".to_owned() });
        weapons.insert(25, Item{ item_type: ItemType::Weapon, damage: 6, armor: 0, name: "Warhammer".to_owned() });
        weapons.insert(40, Item{ item_type: ItemType::Weapon, damage: 7, armor: 0, name: "Longsword".to_owned() });
        weapons.insert(74, Item{ item_type: ItemType::Weapon, damage: 8, armor: 0, name: "Greataxe".to_owned() });

        let mut armor = HashMap::new();
        armor.insert(13, Item{ item_type: ItemType::Armor, damage: 0, armor: 1, name: "Leather".to_owned() });
        armor.insert(31, Item{ item_type: ItemType::Armor, damage: 0, armor: 2, name: "Chainmail".to_owned() });
        armor.insert(53, Item{ item_type: ItemType::Armor, damage: 0, armor: 3, name: "Splintmail".to_owned() });
        armor.insert(75, Item{ item_type: ItemType::Armor, damage: 0, armor: 4, name: "Bandedmail".to_owned() });
        armor.insert(102, Item{ item_type: ItemType::Armor, damage: 0, armor: 5, name: "Platemail".to_owned() });

        let mut rings = HashMap::new();
        rings.insert(25, Item{ item_type: ItemType::Ring, damage: 1, armor: 0, name: "Damage +1".to_owned() });
        rings.insert(50, Item{ item_type: ItemType::Ring, damage: 2, armor: 0, name: "Damage +2".to_owned() });
        rings.insert(100, Item{ item_type: ItemType::Ring, damage: 3, armor: 0, name: "Damage +3".to_owned() });
        rings.insert(20, Item{ item_type: ItemType::Ring, damage: 0, armor: 1, name: "Defense +1".to_owned() });
        rings.insert(40, Item{ item_type: ItemType::Ring, damage: 0, armor: 2, name: "Defense +2".to_owned() });
        rings.insert(80, Item{ item_type: ItemType::Ring, damage: 0, armor: 3, name: "Defense +3".to_owned() });

        Self { weapons, armor, rings }
    }
}

struct Day21;

impl Problem for Day21 {
    type Input = Vec<String>;
    type PartOne = usize;
    type PartTwo = usize;

    fn solve_part_one(input: &Self::Input) -> Self::PartOne {
        let boss = Boss::from_input(input);
        let mut player = Player::new();
        let shop = Shop::create_shop();
        player.cheapest_way_kill_boss(&boss, &shop)
    }

    fn solve_part_two(input: &Self::Input) -> Self::PartTwo {
        0
    }
}

fn main() {
    solve_main::<Day21>();
}
