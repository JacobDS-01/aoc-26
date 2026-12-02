use std::{
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
    collections::HashMap,
};

// Function to read instructions for unlocking from file. 
// Want to return list -> [("L or R", n)]
fn instr_reader(filename: impl AsRef<Path>) -> Vec<String> {
    // Read the file into Vec<String>
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}

fn part1_main() {
    // Read in instrs
    let instrs = &instr_reader("/Users/jacobb/Documents/repos/aoc-26/solutions/src/puzzle2.txt")[0];
    let order = "roygbv".to_string();
    let mut distance = 0;
    //let instrs = "vvvvvv".to_string();
    let mut position = 0;

    // Iterate over chars to calculate distance
    for instr in instrs.chars() {
        let mut its = 0;
        // cycle, iterates circularly, char_indices to save pos, skip_while to return to pos.
        for (i, ch) in order.char_indices().cycle().skip_while(|&(i, _)| i != position) {
           // if matches instantly, max distance
            if instr == ch {
                if its == 0 {
                    distance += 6;
                }
                position = i;
                its = 0;
                break;
            // otherwise incerement until colour is found
            } else {
                distance += 1;
                its += 1;
            };
        };
    };

    // Retrieve top 3, sort first
    //let mut top_k: Vec<_> = gizmos.iter().collect();
    //top_k.sort_by(|a, b| b.1.cmp(a.1));

    // Answer
    println!("{:?}", distance);
}

fn part2_main() {
    // Read in ids
    let instrs = &instr_reader("/Users/jacobb/Documents/repos/aoc-26/solutions/src/puzzle2.txt")[0];
    let order = "roygbv".to_string();
    let mut distance = 0;
    //let instrs = "groovyyoyo".to_string();
    let mut position = 0;

    // Part 2 map to ints -> sort -> map back, run previos
    let mut distance_vec = Vec::<i32>::new();
    for instr in instrs.chars() {
        if instr == 'r' {
            distance_vec.push(6);
        } else if instr == 'o' {
            distance_vec.push(1);
        } else if instr == 'y' {
            distance_vec.push(2);
        } else if instr == 'g' {
            distance_vec.push(3);
        } else if instr == 'b' {
            distance_vec.push(4);
        } else {
            distance_vec.push(5);
        };
    };

    // Sort 
    distance_vec.sort_by(|a, b| b.cmp(a));

    // Map back
    let mut new_instrs = Vec::<char>::new();
    for instr in distance_vec.iter() {
        if *instr == 6i32 {
            new_instrs.push('r');
        } else if *instr == 1i32 {
            new_instrs.push('o');
        } else if *instr == 2i32 {
            new_instrs.push('y');
        } else if *instr == 3i32 {
            new_instrs.push('g');
        } else if *instr == 4i32 {
            new_instrs.push('b');
        } else {
            new_instrs.push('v');
        };
    };

    //println!("{:?}", new_instrs);


    // Iterate over chars to calculate distance
    for instr in new_instrs.iter() {
        let mut its = 0;
        for (i, ch) in order.char_indices().cycle().skip_while(|&(i, _)| i != position) {
            if *instr == ch {
                if its == 0 {
                    distance += 6;
                }
                position = i;
                its = 0;
                break;
            } else {
                distance += 1;
                its += 1;
            };
        };
    };

    // Answer
    println!("{:?}", distance);

}
