use std::time::Instant;

use rustc_hash::FxHashMap;

const INPUT: &str = include_str!("inputs/demo.txt");

fn parse(input: &str) -> impl Iterator<Item = usize> {
    input.trim().lines().map(|l| l.parse::<usize>().unwrap())
}

fn p1(input: &str) -> usize {
    let input = parse(input);
    input.sum()
}

fn p2(input: &str) -> usize {
    let input = parse(input);
    let (count, sum) = input.fold((0, 0.), |(c, s), n| (c + 1, s + n as f64));
    (sum / count as f64).round() as usize
}

fn p3(input: &str) -> usize {
    let input = parse(input);
    let (numbers, digits): (FxHashMap<usize, usize>, FxHashMap<usize, usize>) = input.fold(
        (FxHashMap::default(), FxHashMap::default()),
        |(mut numbers, mut digits), mut n| {
            *numbers.entry(n).or_default() += 1;
            while n > 0 {
                *digits.entry(n % 10).or_default() += 1;
                n /= 10;
            }
            (numbers, digits)
        },
    );
    numbers
        .iter()
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .unwrap()
        * 10
        + digits
            .iter()
            .min_by_key(|(_, v)| *v)
            .map(|(k, _)| k)
            .unwrap()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let input = "123\n456\n789\n";
        assert_eq!(p1(input), 3);
    }

    #[test]
    fn test_p2() {
        let input = "123\n456\n789\n";
        assert_eq!(p2(input), 3);
    }

    #[test]
    fn test_p3() {
        let input = "123\n456\n789\n";
        assert_eq!(p3(input), 3);
    }
}
