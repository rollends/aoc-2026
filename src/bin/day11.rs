use std::fs::{read_to_string};
use std::env::args;
use std::path::{*};
use aoc_2026::day11::{Instruction, make_accumulator};


pub fn main() {
    let input_str_path = 
        args().nth(1)
            .expect("Day 11 executable expects an input file.");
    let input_item_number : isize = 
        args().nth(2)
            .expect("Day 11 executable expects an input item number.").parse()
            .expect("Unable to parse input item number.");
    let input_path = Path::new(&input_str_path).canonicalize().expect("Provided input file does not exist.");

    let prog = read_program(&input_path);

    let system = make_accumulator(input_item_number);
    let costates = prog.coexecute(vec![system]);
    println!("Number of Costates: {}", costates.len());   
}

fn read_program(path : &Path) -> Box<dyn Instruction> {
    let buffer = read_to_string(path).expect("Unable to read file to string.");
    buffer.parse().expect("Unable to parse the program from the file.")
}