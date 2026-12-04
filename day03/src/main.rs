use std::error::Error;
use std::fs;

fn count_squares(forest: &str) -> u32 {
    let mut counter = 0;
    let grid: Vec<&[u8]> = forest.lines().map(str::as_bytes).collect();

    let mut trees = Vec::new();
    for (tl_y, &row) in grid.iter().take(grid.len().saturating_sub(1)).enumerate() {
        trees.clear();
        trees.extend(
            row.iter()
                .enumerate()
                .filter_map(|(i, &c)| (c == b'#').then_some(i)),
        );

        for (elem, &tl_x) in trees.iter().enumerate() {
            for &x in &trees[elem + 1..] {
                // grid[tl_y][tl_x] top-left
                // grid[tl_y][x] top-right
                let dist = x - tl_x;
                if tl_y + dist >= grid.len() {
                    break;
                }
                if grid[tl_y + dist][x] == b'#' && grid[tl_y + dist][tl_x] == b'#' {
                    counter += 1;
                }
            }
        }
    }

    counter
}

fn main() -> Result<(), Box<dyn Error>> {
    let forest = fs::read_to_string("input.txt")?;
    println!("Liczba kwadratow: {}", count_squares(&forest));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn pattern1() {
        let pattern = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};
        assert_eq!(count_squares(pattern), 5);
    }

    #[test]
    fn pattern2() {
        let pattern = indoc! {"
            .##..
            .##.#
            .....
            #.##.
            ..##.
        "};
        assert_eq!(count_squares(pattern), 2);
    }

    #[test]
    fn pattern3() {
        let pattern = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};
        assert_eq!(count_squares(pattern), 30);
    }
}
