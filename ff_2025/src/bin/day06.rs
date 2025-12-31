use std::time::Instant;

const INPUT: &str = include_str!("inputs/day06.txt");

const GRID_SIZE: isize = 1000;

#[derive(Debug)]
struct Bird {
    dx: isize,
    dy: isize,

    x: isize,
    y: isize,
}

impl From<&str> for Bird {
    fn from(value: &str) -> Self {
        let (dx, dy) = value
            .split_once(',')
            .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
            .unwrap();
        Self { dx, dy, x: 0, y: 0 }
    }
}

impl Bird {
    fn step_mut(&mut self, n: isize) {
        self.x = (self.x + self.dx * n).rem_euclid(GRID_SIZE);
        self.y = (self.y + self.dy * n).rem_euclid(GRID_SIZE);
    }

    fn step(&self, n: isize) -> Self {
        Self {
            dx: self.dx,
            dy: self.dy,
            x: (self.x + self.dx * n).rem_euclid(GRID_SIZE),
            y: (self.y + self.dy * n).rem_euclid(GRID_SIZE),
        }
    }

    fn in_center(&self) -> bool {
        // BUG: range not inclusive for 750
        self.x >= 250 && self.x < 750 && self.y >= 250 && self.y < 750
    }
}

fn parse(input: &str) -> impl Iterator<Item = Bird> {
    input.trim().lines().map(Bird::from)
}

fn p1(input: &str) -> usize {
    let birds = parse(input).collect::<Vec<_>>();
    birds.iter().filter(|b| b.step(100).in_center()).count()
}

fn p2(input: &str) -> usize {
    let mut birds = parse(input).collect::<Vec<_>>();
    let mut total = 0;

    for _ in 0..1000 {
        birds.iter_mut().for_each(|b| {
            b.step_mut(3600 % 1_000);
            if b.in_center() {
                total += 1;
            }
        });
    }

    total
}

fn p3(input: &str) -> usize {
    let mut birds = parse(input).collect::<Vec<_>>();
    let mut total = 0;

    for _ in 0..1000 {
        birds.iter_mut().for_each(|b| {
            b.step_mut(31_556_926 % 1_000);
            if b.in_center() {
                total += 1;
            }
        });
    }

    total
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
