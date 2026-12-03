fn main() {
    let input: &'static str = include_str!("./../input.txt");
    let grid: Vec<&str> = input.trim().split('\n').collect();

    let mut squares = 0;

    for (i, row) in grid.iter().enumerate() {
        for (index, space) in row.chars().enumerate() {
            if space == '.' {
                continue;
            }

            for col in index + 1..row.len() {
                let character = row.chars().nth(col).unwrap();

                if character == '.' {
                    continue;
                }

                let xcomps = (index, col);
                let side = col - index;

                if side + i >= grid.len() {
                    break;
                }

                let y1 = grid[i + side].chars().nth(xcomps.0).unwrap();
                let y2 = grid[i + side].chars().nth(xcomps.1).unwrap();

                if y1 == '.' || y2 == '.' {
                    continue;
                }

                squares += 1;
            }
        }
    }

    println!("Squares: {}", squares);
}
