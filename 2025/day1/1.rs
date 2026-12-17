use std::fs;
use std::io;
use std::io::BufRead;
use std::path::Path;

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

#[derive(Debug)]
struct Rotation {
    direction: Direction,
    distance: i32,
}

const INPUT_FILENAME: &str = "input.txt";

pub fn read_lines(filename: &Path) -> io::BufReader<fs::File> {
    let file = fs::File::open(filename).expect("Problem opening the file");
    io::BufReader::new(file)
}

fn read_rotations(input_filename: &Path) -> Vec<Rotation> {
    let mut rotations = Vec::new();
    let lines_buffer = read_lines(input_filename);

    for line in lines_buffer.lines() {
        let line = line.expect("Unable to read line");
        let (direction_char, distance_str) = line.split_at(1);
        let direction = match direction_char {
            "L" => Direction::Left,
            "R" => Direction::Right,
            _ => panic!("Unknown direction: {}", direction_char)
        };
        let distance = distance_str.parse::<i32>().unwrap();
        let rotation = Rotation {
            direction,
            distance,
        };
        rotations.push(rotation);
    }
    rotations
}

fn count_zero_crosses(start: i32, rotations: &Vec<Rotation>) -> (i32, i32) {
    let mut current = start;
    let mut count1 = 0;
    let mut count2 = 0;

    for rotation in rotations {
        let direction = match rotation.direction {
            Direction::Right => 1,
            Direction::Left => -1,
        };

        let mut laps = rotation.distance;

        while laps > 0 {
            current += direction;
            current = (current % 100 + 100) % 100;

            if current == 0 {
                count2 += 1;
            }

            laps -= 1;
        }

        if current == 0 {
            count1 += 1;
        }
    }

    (count1, count2)
}


fn main() {
    let starting_point = 50;
    let rotations = read_rotations(Path::new(INPUT_FILENAME));

    // dbg!(&rotations);

    let answer = count_zero_crosses(starting_point, &rotations);

    println!("Answer1: {}", answer.0);
    println!("Answer2: {}", answer.1);
}
