fn main() {
    let input: &'static str = include_str!("./../input.txt").trim();

    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total_distance = 0;
    let mut index = 0;

    for character in input.chars() {
        let (distance, curr_index) = find_distance(&colors, index, character);
        total_distance += distance;
        index = curr_index;
    }

    println!("Total Distance: {}", total_distance);
}

fn find_distance(colors: &[char], start_index: u32, character: char) -> (u32, u32) {
    let index = start_index;

    let mut curr_index = index;
    let mut distance = 0;
    loop {
        curr_index += 1;
        if curr_index as usize == colors.len() {
            curr_index = 0;
        }

        distance += 1;
        if *colors.get(curr_index as usize).unwrap() == character {
            break;
        }
    }

    (distance, curr_index)
}
