use std::collections::HashMap;
use std::fs;

fn main() {
    task("./input");
}

fn task(path: &str) {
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

    // Returns the count sum for the 3 most and 3 least common thing_ids
    let task1_total = thing_totaller(&things_vec[..3]);
    let task2_total = thing_totaller(&things_vec[things_vec.len() - 3..]);
    println!("Task 1: {}\nTask 2: {}", task1_total, task2_total)
}

// Computes the sum of thing_id counts for 3 provided things
fn thing_totaller(things: &[(&&str, &u32)]) -> u32 {
    let err_msg = "invalid (non numeric) id";
    return things[0].0.parse::<u32>().expect(err_msg)
        * things[1].0.parse::<u32>().expect(err_msg)
        * things[2].0.parse::<u32>().expect(err_msg);
}
