use std::path::Path;

pub fn day_three() -> u64 {
    let grid_input = Path::new("./day_3_input.txt");
    let file = std::fs::read_to_string(grid_input).unwrap();

    let forest = Forest::new(file.as_str());

    forest.find_all_squares()
}

struct Forest {
    grid: Vec<char>,
    height: usize,
    width: usize,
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
                count += 1
            }

            count
        };
        let height = 1 + count_newlines as usize;
        let rows = input
            .chars()
            .filter(|letter| *letter == '#' || *letter == '.')
            .collect::<Vec<_>>();

        Self {
            grid: rows,
            height,
            width,
        }
    }

    fn get(&self, column: usize, row: usize) -> Position {
        if column >= self.width || row >= self.height {
            return Position::OutOfBounds;
        }

        let position = row * self.height + column;

        let Some(position) = self.grid.get(position) else {
            return Position::OutOfBounds;
        };

        Position::Found(position.clone())
    }

    fn find_all_squares(&self) -> u64 {
        let mut count = 0;

        for row in 0..self.height {
            for column in 0..self.width {
                let curr_pos = self.get(column, row);

                if let Position::Found(spot) = curr_pos
                    && spot == '#'
                {
                    count += self.get_squares_count(column, row);
                }
            }
        }

        count
    }

    fn get_squares_count(&self, column: usize, row: usize) -> u64 {
        let mut count = 0;

        for curr_col in (column + 1)..self.width {
            if let Position::Found(spot) = self.get(curr_col, row)
                && spot == '#'
            {
                let distance_between_trees = curr_col - column;
                let below_right_tree = self.get(curr_col, row + distance_between_trees);
                let below_left_tree = self.get(column, row + distance_between_trees);

                let Position::Found(curr_spot) = below_left_tree else {
                    continue;
                };
                if curr_spot != '#' {
                    continue;
                }

                let Position::Found(curr_spot) = below_right_tree else {
                    continue;
                };
                if curr_spot != '#' {
                    continue;
                }

                count += 1;
            }
        }

        count
    }
}

enum Position {
    Found(char),
    OutOfBounds,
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
    fn test_count_squares() {
        let string_grid = r#"#...#
                .....
                .....
                .....
                #...#"#;

        let grid = Forest::new(string_grid);
        let count = grid.find_all_squares();
        assert!(count == 1, "{}", count);

        let string_grid = r#"#...#..
        .......
        ..#...#
        .......
        #...#..
        .......
        ..#...#"#;
        let grid = Forest::new(string_grid);
        let count = grid.find_all_squares();
        assert!(count == 2, "{}", count);

        let string_grid = r#"#.#.#
        .....
        #.#.#
        .....
        #.#.#"#;

        let grid = Forest::new(string_grid);
        let count = grid.find_all_squares();
        assert!(count == 5, "{}", count);

        let string_grid = r#"#####
        #####
        #####
        #####
        #####"#;

        let grid = Forest::new(string_grid);
        let count = grid.find_all_squares();
        assert!(count == 30, "{}", count);
    }
}
