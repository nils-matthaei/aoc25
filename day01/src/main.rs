use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

const SAMPLE_PATH: &str = "input/01_sample";
const INPUT_PATH: &str = "input/01_input";

enum Direction {
    R,
    L,
}

impl Direction {
    fn from_str(c: &str) -> Self {
        match c {
            "R" => {
                return Direction::R;
            }
            "L" => return Direction::L,
            _ => {} // pretend error handling
        }
        return Direction::L;
    }
}

struct Dial {
    position: isize,
}

impl Dial {
    fn new() -> Self {
        return Dial { position: 50 };
    }

    fn rotate(&mut self, direction: Direction, mut clicks: isize) -> (isize, isize) {
        let pre_pos = self.position;
        // println!("PRE POS: {pre_pos}");
        let mut zero_count: isize = clicks / 100;
        // println!("DIVISION {zero_count}");
        clicks %= 100;
        match direction {
            Direction::R => {
                self.position += clicks;
                if self.position > 99 {
                    zero_count += 1;
                    // println!("RROT {zero_count}");
                    self.position %= 100;
                    return (self.position, zero_count);
                }
            }
            Direction::L => {
                self.position -= clicks;
                if self.position < 0 {
                    if pre_pos != 0 {
                        zero_count += 1;
                    }
                    // println!("LROT {zero_count}");
                    self.position = 100 + self.position;
                }
            }
        }

        if self.position == 0 {
            zero_count += 1;
            // println!("ISZERO {zero_count}");
        };
        return (self.position, zero_count);
    }
}

fn main() {
    println!("Advent of Code 2025: Day 1");

    let mut dial = Dial::new();
    let mut passwd = 0;
    let mut passwd2 = 0;

    if let Ok(lines) = read_lines(INPUT_PATH) {
        for line in lines.flatten() {
            let (direction_str, clicks_str) = line.split_at(1);
            let direction = Direction::from_str(direction_str);
            let clicks = isize::from_str_radix(clicks_str, 10).ok().unwrap();

            // println!("INSTR {line}");
            let (dial_pos, zero_count) = dial.rotate(direction, clicks);

            if dial_pos == 0 {
                passwd += 1;
            }

            passwd2 += zero_count;
        }
    }

    println!("The password is: {passwd}");
    println!("The method 0x434C49434B password is: {passwd2}");
}
