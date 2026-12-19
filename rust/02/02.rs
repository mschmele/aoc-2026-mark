
use std::collections::VecDeque;
use std::fs;

fn read_sequence(filename: &str) -> Vec<char> {
    fs::read_to_string(filename)
        .expect("Could not read input file")
        .trim()
        .chars()
        .collect()
}

fn next_in_queue(queue: &mut VecDeque<char>) -> char {
    let item = queue.pop_front().unwrap();
    queue.push_back(item);
    item
}

fn advance_robot_to(
    queue: &mut VecDeque<char>,
    destination: char,
) -> usize {
    let mut count = 0;

    loop {
        next_in_queue(queue);
        count += 1;

        if queue.front() == Some(&destination) {
            return count;
        }
    }
}

fn process_instructions(sequence: &[char]) -> usize {
    let mut queue: VecDeque<char> =
        ['r', 'o', 'y', 'g', 'b', 'v'].into();

    let mut total_moves = 0;

    for &instruction in sequence {
        let moves = advance_robot_to(&mut queue, instruction);
        total_moves += moves;
    }

    total_moves
}

fn main() {
    let sequence = read_sequence("input.txt");
    let result = process_instructions(&sequence);

    println!("{result}");
}
