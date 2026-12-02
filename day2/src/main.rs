use std::collections::HashMap;
use std::fs;

fn main() {
    task1("./input");
}

fn task1(path: &str) {
    let input_str = fs::read_to_string(path).expect("input file should be present and readable");

    let waypoint_index =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut cur_waypoint = 'r';
    let mut total_dist = 0;
    for waypoint in input_str.trim().chars() {
        let target_waypoint = waypoint;
        total_dist += dist_calc(cur_waypoint, target_waypoint, &waypoint_index);
        cur_waypoint = target_waypoint;
    }
    println!("Total Distance: {}", total_dist)
}

// Takes two chars representing waypoints, and a map of their sequence positions
// Returns the min distance from the start to target waypoint
fn dist_calc(
    start_waypoint: char,
    target_waypoint: char,
    waypoint_index: &HashMap<char, u32>,
) -> u32 {
    let start_pos = waypoint_index
        .get(&start_waypoint)
        .expect("invalid waypoint");
    let target_pos = waypoint_index
        .get(&target_waypoint)
        .expect("invalid waypoint");

    if start_pos < target_pos {
        target_pos - start_pos
    } else {
        (waypoint_index.len() as u32 - start_pos) + target_pos
    }
}
