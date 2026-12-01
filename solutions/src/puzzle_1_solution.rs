// Puzzle 1 -> use hashap + entry api

use std::{
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
    collections::HashMap,
};

// Function to read instructions for unlocking from file. 
// Want to return list -> [("L or R", n)]
fn ids_reader(filename: impl AsRef<Path>) -> Vec<String> {
    // Read the file into Vec<String>
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}


fn main() {
    // Create the hash map
    let mut gizmos = HashMap::new();

    // Read in ids
    let ids = ids_reader("/Users/jacobb/Documents/repos/aoc-26/solutions/src/puzzle1.txt");

    // Iterate over ids and create key or update value
    for id in ids.iter() {
        gizmos.entry(id).and_modify(|counter| *counter += 1).or_insert(1);
    }

    // Retrieve top 3, sort first
    let mut top_k: Vec<_> = gizmos.iter().collect();
    top_k.sort_by(|a, b| b.1.cmp(a.1));

    // Answer
    //println!("{:?}", top_k);
}
