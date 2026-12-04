use crate::{day_one::day_one, day_two::day_two};

fn main() {
    let (least_common, most_common) = day_one();
    println!(
        "most common: {}, least common: {}",
        most_common, least_common
    );
    let (waypoint_initial_distance_travelled, rearranged_distance_travelled) = day_two();
    println!(
        "initial distance travelled: {}, rearranged distance travelled: {}",
        waypoint_initial_distance_travelled, rearranged_distance_travelled
    );
}

mod day_one {
    use std::{collections::HashMap, path::Path};

    pub fn day_one() -> (u64, u64) {
        let day_1_input = Path::new("./day_1_input.txt");
        let file = std::fs::read_to_string(day_1_input).unwrap();
        let numbers: Vec<u64> = file
            .split("\r\n")
            .filter(|text| !text.is_empty())
            .map(|text| text.parse::<u64>().unwrap())
            .collect();

        let mut map: HashMap<u64, u64> = HashMap::new();

        for number in numbers {
            let entry = map.entry(number).or_insert(0);
            *entry += 1
        }
        let mut id_counts = map.into_iter().collect::<Vec<(_, _)>>();
        id_counts.sort_by(|a, b| a.1.cmp(&b.1));
        let (first, second, third) = (
            id_counts.iter().nth(0).unwrap(),
            id_counts.iter().nth(1).unwrap(),
            id_counts.iter().nth(2).unwrap(),
        );

        let (last, second_last, third_last) = (
            id_counts.iter().nth_back(0).unwrap(),
            id_counts.iter().nth_back(1).unwrap(),
            id_counts.iter().nth_back(2).unwrap(),
        );

        (
            first.0 * second.0 * third.0,
            last.0 * second_last.0 * third_last.0,
        )
    }
}

mod day_two {
    use std::{collections::HashMap, path::Path};

    pub fn day_two() -> (u64, u64) {
        let day_2_input = Path::new("./day_2_input.txt");
        let input = std::fs::read_to_string(day_2_input).unwrap();
        let mut instructions = input
            .split("")
            .filter(|char| {
                *char != "" && *char != " " && *char != "\n" && *char != "\r\n" && *char != "\r"
            })
            .collect::<Vec<&str>>();

        let initial_distance_traveled = find_distance_traveled(&instructions);

        let sort_order =
            HashMap::from([("r", 6), ("o", 1), ("y", 2), ("g", 3), ("b", 4), ("v", 5)]);

        instructions.sort_by(|a, b| {
            let a_val = sort_order.get(a);
            let b_val = sort_order.get(b);

            b_val.cmp(&a_val)
        });

        let rearranged_distance_traveled = find_distance_traveled(&instructions);

        (initial_distance_traveled, rearranged_distance_traveled)
    }

    fn find_distance_traveled(instructions: &[&str]) -> u64 {
        let pattern_len = 6;
        let point_index_map =
            HashMap::from([("r", 0), ("o", 1), ("y", 2), ("g", 3), ("b", 4), ("v", 5)]);

        let mut current_waypoint: &str = "r";
        let mut distance_traveled: u64 = 0;
        for next_waypoint in instructions.iter() {
            let next_waypoint_index = point_index_map.get(next_waypoint).unwrap();

            let current_waypoint_index = point_index_map.get(current_waypoint).unwrap();
            if next_waypoint_index > current_waypoint_index {
                distance_traveled += next_waypoint_index - current_waypoint_index;
            } else {
                distance_traveled += next_waypoint_index + pattern_len - current_waypoint_index;
            }

            current_waypoint = next_waypoint;
        }

        distance_traveled
    }
}
