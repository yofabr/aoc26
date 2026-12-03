const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input: &'static str = include_str!("./../input.txt").trim();
    let mut total_distance = 0;
    let mut index = 0;
    let arranged = find_arrangement(input);
    for character in arranged.as_str().chars() {
        let (distance, curr_index) = find_distance(index, character);
        total_distance += distance;
        index = curr_index;
    }

    println!("Total Distance: {}", total_distance);
}

fn find_arrangement(input: &str) -> String {
    let mut inputs: Vec<char> = input.trim().chars().collect();
    let length = inputs.len();
    let mut new_arrangement: Vec<char> = vec![];
    for (i, c) in inputs.iter().enumerate() {
        if *c == 'r' {
            new_arrangement.push('r');
            inputs.remove(i);
            break;
        }
    }

    let mut current_character = (
        COLORS
            .iter()
            .position(|x| *x == new_arrangement[0])
            .unwrap(),
        new_arrangement[0],
    );

    loop {
        if new_arrangement.len() == length {
            break;
        }

        let (mut largest_distance, mut furthest_char_index, mut inputs_index) = (0, 0, 0);
        for (i, ch) in inputs.clone().iter().enumerate() {
            let (distance, index) = find_distance(current_character.0 as u32, *ch);
            if distance > largest_distance {
                largest_distance = distance;
                furthest_char_index = index;
                inputs_index = i;
            }
        }

        let color = *COLORS.get(furthest_char_index as usize).unwrap();
        new_arrangement.push(color);
        inputs.remove(inputs_index);

        current_character.0 = furthest_char_index as usize;
        current_character.1 = color;
    }

    new_arrangement.into_iter().collect::<String>()
}
fn find_distance(start_index: u32, character: char) -> (u32, u32) {
    let index = start_index;

    let mut curr_index = index;
    let mut distance = 0;
    loop {
        curr_index += 1;
        if curr_index as usize == COLORS.len() {
            curr_index = 0;
        }

        distance += 1;
        if *COLORS.get(curr_index as usize).unwrap() == character {
            break;
        }
    }

    (distance, curr_index)
}
