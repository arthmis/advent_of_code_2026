use std::path::Path;

pub fn day_three() -> u64 {
    let grid_input = Path::new("./day_3_input.txt");
    let file = std::fs::read_to_string(grid_input).unwrap();

    let forest = Forest::new(file.as_str());

    forest.find_all_squares()
}

struct Forest {
    grid: Vec<ForestSpot>,
    height: usize,
    width: usize,
}

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
struct ForestSpot {
    data: char,
    row: usize,
    column: usize,
}

impl Forest {
    fn new(input: &str) -> Self {
        let count_newlines = {
            let mut count = 0;
            for char in input.chars() {
                if char == '\n' {
                    count += 1
                }
            }
            count
        };
        let width = {
            let mut count = 0;
            for char in input.chars() {
                if char == '\n' {
                    break;
                }
                count += 1;
            }

            count
        };
        let height = 1 + count_newlines as usize;
        let rows = input
            .chars()
            .filter(|letter| *letter == '#' || *letter == '.')
            .collect::<Vec<_>>();

        let mut mapped_rows = Vec::with_capacity(rows.len());
        for row in 0..height {
            for column in 0..width {
                let val = rows[row * height + column];
                mapped_rows.push(ForestSpot {
                    data: val,
                    row,
                    column,
                })
            }
        }

        Self {
            grid: mapped_rows,
            height,
            width,
        }
    }

    fn find_all_squares(&self) -> u64 {
        let mut count = 0;
        for spot in self.grid.iter() {
            if spot.data == '#' {
                count += self.get_squares_count_including_rotated_squares(spot.column, spot.row);
            }
        }

        count
    }

    fn get_squares_count_including_rotated_squares(&self, column: usize, row: usize) -> u64 {
        let mut count = 0;
        let first_tree = self.grid[self.index(column, row)];
        let mut next_starting_tree: Option<ForestSpot> = None;

        let find_next_tree = |curr_index: &mut usize| -> Option<ForestSpot> {
            while *curr_index < self.grid.len() {
                let curr_spot = self.grid[*curr_index];
                if self.grid[*curr_index].data == '#' {
                    *curr_index += 1;
                    return Some(curr_spot);
                }

                *curr_index += 1;
            }
            None
        };

        let find_last_trees = |mut curr_index: &mut usize,
                               edge_len: f64,
                               first_tree,
                               second_tree: ForestSpot|
         -> u64 {
            while let Some(third_tree) = find_next_tree(&mut curr_index) {
                let distance_to_first = Forest::distance_between_spots(first_tree, third_tree);

                if distance_to_first != edge_len {
                    continue;
                }
                let index_to_continue_from = *curr_index;

                while let Some(last_tree) = find_next_tree(&mut curr_index) {
                    let distance_to_second = Forest::distance_between_spots(second_tree, last_tree);
                    let distance_to_third = Forest::distance_between_spots(third_tree, last_tree);
                    let distance_to_first = Forest::distance_between_spots(first_tree, last_tree);
                    let distance_between_second_and_third =
                        Forest::distance_between_spots(third_tree, second_tree);

                    if distance_to_second == distance_to_third
                        && distance_to_second == edge_len
                        && distance_to_first == distance_between_second_and_third
                    {
                        return 1;
                    }
                }
                *curr_index = index_to_continue_from + 1;
            }

            return 0;
        };

        let mut curr_spot = self.index(column, row) + 1;

        // loop through till a second tree is found
        // calculate the distance to first tree
        // continue looping through array to find a tree that is the same distance as the one
        // found so far
        // if found then continue looping to find a tree that is the same distance to the
        // second and third points
        // once found or not, add the second tree to a set of second trees that have been visited
        // for this first tree's iteration
        while curr_spot < self.grid.len() {
            let second_tree = find_next_tree(&mut curr_spot);
            let Some(second_tree) = second_tree else {
                return count;
            };

            let edge_len = Forest::distance_between_spots(first_tree, second_tree);

            next_starting_tree = Some(second_tree);

            count += find_last_trees(&mut curr_spot, edge_len, first_tree, second_tree);
            let next_starting_point = next_starting_tree.unwrap();
            let next_starting_point =
                self.index(next_starting_point.column, next_starting_point.row);
            curr_spot = next_starting_point + 1;
        }
        count
    }

    fn index(&self, column: usize, row: usize) -> usize {
        row * self.height + column
    }

    fn distance_between_spots(spot_one: ForestSpot, spot_two: ForestSpot) -> f64 {
        euclidean_distance(
            (spot_one.column, spot_one.row),
            (spot_two.column, spot_two.row),
        )
    }
}

fn euclidean_distance(p1: (usize, usize), p2: (usize, usize)) -> f64 {
    let x_diff = (p1.0 as isize - p2.0 as isize) as f64;
    let y_diff = (p1.1 as isize - p2.1 as isize) as f64;

    (x_diff.powf(2.) + y_diff.powf(2.)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_grid() {
        let string_grid = r#"#...#
                .....
                .....
                .....
                #...#"#;

        let grid = Forest::new(string_grid);
        assert!(grid.height == 5, "{}", grid.height);
        assert!(grid.width == 5, "{}", grid.width);

        let string_grid = r#"#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#"#;
        let grid = Forest::new(string_grid);
        assert!(grid.height == 7, "{}", grid.height);
        assert!(grid.width == 7, "{}", grid.width);
    }

    #[test]
    fn test_count_squares_with_rotated_squares() {
        let string_grids = vec![
            r#"#...#
                    .....
                    .....
                    .....
                    #...#"#,
            r#".#...
                    ....#
                    .....
                    #....
                    ...#."#,
            r#"..#..
                    .....
                    #...#
                    .....
                    ..#.."#,
            r#"....#..
                    .......
                    #......
                    .......
                    ......#
                    .......
                    ..#...."#,
        ];

        for grid in string_grids {
            let grid = Forest::new(grid);
            let count = grid.find_all_squares();
            assert!(count == 1, "{}", count);
        }

        let string_grids = vec![
            r#"#..#..#
                    .......
                    .......
                    #..#..#
                    .......
                    .......
                    #..#..#"#,
            r#"..#....
                    ....#..
                    .#....#
                    ...#...
                    #....#.
                    ..#....
                    ....#.."#,
        ];

        for grid in string_grids {
            let grid = Forest::new(grid);
            let count = grid.find_all_squares();
            assert!(count == 6, "{}", count);
        }

        let string_grids = vec![
            r#"#.###
            .##.#
            ##.##
            .#.#.
            .##.#"#,
        ];

        for grid in string_grids {
            let grid = Forest::new(grid);
            let count = grid.find_all_squares();
            assert!(count == 5, "{}", count);
        }

        let string_grids = vec![
            r#"#######
            #######
            #######
            #######
            #######
            #######
            #######"#,
        ];

        for grid in string_grids {
            let grid = Forest::new(grid);
            let count = grid.find_all_squares();
            assert!(count == 196, "{}", count);
        }
    }
}
