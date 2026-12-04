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

    let sort_order = HashMap::from([("r", 6), ("o", 1), ("y", 2), ("g", 3), ("b", 4), ("v", 5)]);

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
