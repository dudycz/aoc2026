use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let mut counts = HashMap::<u32, usize>::new();
    for line in read_to_string("input.txt").unwrap().lines() {
        *counts.entry(line.trim().parse().unwrap()).or_default() += 1;
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let most_common: u64 = sorted.iter().take(3).map(|(v, _)| *v as u64).product();
    let least_common: u64 = sorted
        .iter()
        .rev()
        .take(3)
        .map(|(v, _)| *v as u64)
        .product();

    println!("Most common: {most_common}");
    println!("Least common: {least_common}");
}
