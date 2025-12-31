use std::time::Instant;

const INPUT: &str = include_str!("inputs/01.txt");

fn parse(input: &str) -> impl Iterator<Item = &str> {
    input.trim().lines()
}

fn p1(input: &str) -> usize {
    parse(input).map(|l| l.len() / 2).sum()
}

fn p2(input: &str) -> usize {
    parse(input)
        .map(|l| l.len() / 2)
        .filter(|l| l.is_multiple_of(2))
        .sum()
}

fn p3(input: &str) -> usize {
    parse(input)
        .filter(|l| !l.contains('e'))
        .map(|l| l.len() / 2)
        .sum()
}

fn main() {
    let now = Instant::now();
    let solution = p1(INPUT);
    println!("p1 {:?} {}", now.elapsed(), solution);

    let now = Instant::now();
    let solution = p2(INPUT);
    println!("p2 {:?} {}", now.elapsed(), solution);

    let now = Instant::now();
    let solution = p3(INPUT);
    println!("p3 {:?} {}", now.elapsed(), solution);
}
