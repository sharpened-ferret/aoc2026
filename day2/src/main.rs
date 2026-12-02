use std::collections::HashMap;
use std::fs;

fn main() {
    let input_path = "./input";
    let file_str =
        fs::read_to_string(input_path).expect("input file should be present and readable");
    let input = file_str.trim();

    let sequence = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    println!("Task 1: {}", total_dist(input, &sequence));
    println!("Task 2: {}", total_dist(&route_optimiser(input), &sequence))
}

// Calculates the total distance travelled for a set of instructions
fn total_dist(input: &str, sequence: &HashMap<char, u32>) -> u32 {
    let mut cur_waypoint = 'r';
    let mut total_dist = 0;
    for waypoint in input.chars() {
        let target_waypoint = waypoint;
        total_dist += dist_delta(cur_waypoint, target_waypoint, &sequence);
        cur_waypoint = target_waypoint;
    }
    total_dist
}

// Reorders a string of instructions to maximise the distance travelled
fn route_optimiser(input: &str) -> String {
    // Maps the number of each instruction available to use
    let mut instructions: HashMap<char, u32> = HashMap::new();
    for instruction in input.chars() {
        let count = instructions.entry(instruction).or_insert(0);
        *count += 1;
    }

    let mut optimised_route: String = String::new();
    let mut cur_pos = 0;
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    for _ in 0..input.len() {
        // Loops over the available instructions
        // sorted by the greatest travel distance from the current position
        for i in 0..waypoints.len() {
            let offset: i32 = cur_pos - i as i32;
            let waypoint_num = offset.rem_euclid(6);
            let instruction = waypoints[waypoint_num as usize];
            let count = instructions.entry(instruction).or_insert(0);

            // Checks there are still instances of the current instruction
            // available to use in the route
            if *count != 0 {
                *count -= 1;
                optimised_route.push(instruction);
                cur_pos = waypoint_num;
                break;
            }
        }
    }
    return optimised_route;
}

// Takes two chars representing waypoints, and a map of their sequence positions
// Returns the min distance from the start to the target waypoint
fn dist_delta(start_waypoint: char, target_waypoint: char, sequence: &HashMap<char, u32>) -> u32 {
    let start_pos = sequence.get(&start_waypoint).expect("invalid waypoint");
    let target_pos = sequence.get(&target_waypoint).expect("invalid waypoint");

    if start_pos < target_pos {
        target_pos - start_pos
    } else {
        (sequence.len() as u32 - start_pos) + target_pos
    }
}
