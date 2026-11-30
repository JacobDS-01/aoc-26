// puzzle 1: 2025 for testing 
// Idea - create a circular doubly linked list for traversal
// Read instruction list, execute, count when 0 node is touched? 
use cdll::CircularList;
use std::{
    fs::File,
    io::{prelude::*, BufReader},
    path::Path,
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

// Function to convert instructions to vector of rotations
fn instr_parse(instrs: Vec<String>) -> Vec<i32> {
    let mut _output : Vec<i32> = Vec::new();
    let left: String = String::from("L");
    let right: String = String::from("R");

    for instr in instrs.iter() {
        let mut slice = instr.chars(); // Get the string slice
        let ch = slice.next().unwrap().to_string(); // Retrieve "L" or "R"
        let rots = slice.as_str(); // Retrieve num
        let num: i32 = rots.parse().expect("Not a valid i32"); // Parse to i32
        let mut _final = 0i32;

        if ch == left {
            _final = -num;
        } else if ch == right {
            _final = num;
        } else {
            println!("Da Hell")
        }

        _output.push(_final);
    };
    return _output;
}

fn main() {
    println!("Door unlocking program.");

    // Create the 'door lock' array
    let mut doorlock: CircularList<u8> = CircularList::new();
    let min = 0u8;
    let max = 99u8;
    let mut _pwd = 0u32;

    // Insert elemetns
    for n in min..=max {
        doorlock.push_back(n);
    };
    doorlock.rotate(50);
    assert_eq!(doorlock.front(), Some(&50));
    //println!("{:?}", doorlock); 

    // Read instructions from file
    let lines = instr_reader("/Users/jacobb/Documents/repos/aoc-26/practice/auc-2025/src/puzzle_1.txt");

    // Compute pwd
    //let mut _test_lines : Vec<String> = Vec::new();
    //_test_lines.push("L50".to_string());
    //_test_lines.push("R7".to_string());
    //_test_lines.push("L1".to_string());

    let parsed_instrs = instr_parse(lines);
    //println!("{:?}", parsed_instrs[0:5]);

    // Perform rotations
    for instr in parsed_instrs.iter() {
        let rots : isize = *instr as isize;
        doorlock.rotate(rots);

        if doorlock.front() == Some(&0) {
            _pwd += 1;
        };
    }

    println!("{:?}", _pwd);

}