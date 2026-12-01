use std::collections::HashMap;
use std::fs;

fn main() {
    task1("./input");
}

fn task1(path: &str) {
    let input_str = fs::read_to_string(path).expect("input file should be present and readable");
    let input = input_str.lines();

    // Creates a map of thing_id -> count
    let mut things: HashMap<&str, u32> = HashMap::new();
    for line in input {
        things
            .entry(line)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    // Sorts the map by thing_id count
    let mut things_vec: Vec<_> = things.iter().collect();
    things_vec.sort_by(|a, b| b.1.cmp(a.1));

    // Computes the sum of the top 3 thing_id counts
    let err_msg = "invalid (non numeric) id";
    let id_total = things_vec[0].0.parse::<u32>().expect(err_msg)
        * things_vec[1].0.parse::<u32>().expect(err_msg)
        * things_vec[2].0.parse::<u32>().expect(err_msg);
    println!("{}", id_total)
}
