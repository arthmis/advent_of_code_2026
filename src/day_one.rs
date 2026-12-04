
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
