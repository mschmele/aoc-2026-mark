use std::fs::read_to_string;
use std::collections::HashMap;

fn read_lines(filename: &str) -> Vec<String> {
    read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn get_element_counts(lines: &[String]) -> Vec<(String, usize)> {
    let mut element_map = HashMap::new();

    for line in lines {
        element_map
            .entry(line.clone())
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted_counts: Vec<_> = element_map.into_iter().collect();

    sorted_counts.sort_by(|a, b| a.1.cmp(&b.1).reverse());

    sorted_counts.into_iter().take(3).collect()
}

fn get_top_product(sorted_counts: &[(String, usize)]) -> usize {
    sorted_counts.iter().fold(1, |acc, e| acc * e.0.parse::<usize>().unwrap())
}

fn main() {
    let lines = read_lines("input2.txt");
    let element_counts = get_element_counts(&lines);

    println!("{}", get_top_product(&element_counts));
}