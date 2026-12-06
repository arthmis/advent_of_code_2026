mod day_one;
mod day_three;
mod day_two;

use crate::{day_one::day_one, day_three::day_three, day_two::day_two};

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

    let squares_in_forest = day_three();
    println!("squares found in forest: {}", squares_in_forest);
}
