use std::collections::HashMap;

fn main() {
    let input: &'static str = include_str!("./../input.txt");
    let input_grid: Vec<i32> = input
        .lines()
        .filter_map(|x| x.trim().parse::<i32>().ok())
        .collect();

    let mut repeated: HashMap<i32, i32> = HashMap::new();

    for c in input_grid {
        if repeated.contains_key(&c) {
            repeated.insert(c, repeated.get(&c).unwrap() + 1);
        } else {
            repeated.insert(c, 1);
        }
    }

    let mut top_most: Vec<i32> = vec![];

    for _i in 0..3 {
        let mut top_repeated: (i32, i32) = (1, 1);
        for (k, v) in repeated.iter() {
            if v > &top_repeated.1 {
                top_repeated.0 = *k;
                top_repeated.1 = *v;
            }
        }

        repeated.remove(&top_repeated.0);
        top_most.push(top_repeated.0);
    }

    let output = top_most[0] * top_most[1] * top_most[2];

    println!("{}", output);
}
