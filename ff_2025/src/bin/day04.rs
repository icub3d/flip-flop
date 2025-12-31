use std::time::Instant;

const INPUT: &str = include_str!("inputs/day04.txt");

fn parse(input: &str) -> impl Iterator<Item = (isize, isize)> {
    input.trim().lines().map(|l| {
        let mut pp = l.split(',').map(|v| v.parse::<isize>().unwrap());
        (pp.next().unwrap(), pp.next().unwrap())
    })
}

fn p1(input: &str) -> isize {
    parse(input)
        .scan((0, 0), |(pr, pc), (r, c)| {
            let dist = (r - *pr).abs() + (c - *pc).abs();
            *pr = r;
            *pc = c;
            Some(dist)
        })
        .sum()
}

fn p2(input: &str) -> isize {
    parse(input)
        .scan((0, 0), |(pr, pc), (r, c)| {
            let dist = (r - *pr).abs().max((c - *pc).abs());
            *pr = r;
            *pc = c;
            Some(dist)
        })
        .sum()
}

fn p3(input: &str) -> isize {
    let mut trash = parse(input).collect::<Vec<_>>();
    trash.sort_by_key(|(r, c)| (*r).abs() + (*c).abs());
    trash
        .into_iter()
        .scan((0, 0), |(pr, pc), (r, c)| {
            let dist = (r - *pr).abs().max((c - *pc).abs());
            *pr = r;
            *pc = c;
            Some(dist)
        })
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
