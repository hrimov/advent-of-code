use std::fs;
use std::io;
use std::io::BufRead;
use std::path::Path;

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
}

const INPUT_FILENAME: &str = "input.txt";

pub fn read_lines(filename: &Path) -> io::BufReader<fs::File> {
    let file = fs::File::open(filename).expect("Problem opening the file");
    io::BufReader::new(file)
}

fn read_ranges(input_filename: &Path) -> Vec<Range> {
    let mut ranges = Vec::new();
    let lines_buffer = read_lines(input_filename);

    for line in lines_buffer.lines() {
        let line = line.expect("Problem reading file");
        let line = line.trim();
        let raw_ranges = line.split(",").collect::<Vec<&str>>();

        for raw_range in raw_ranges {
            let (start, end) = raw_range.split_once('-').unwrap();
            let range = Range {start: start.parse::<u64>().unwrap(), end: end.parse::<u64>().unwrap() };
            ranges.push(range);
        }

    }
    ranges
}

fn find_invalid_ids_for_range(range: Range) -> Vec<u64> {
    let mut invalid_ids: Vec<u64> = Vec::new();

    for num in range.start..=range.end {
        let chars = num.to_string().chars().collect::<Vec<char>>();

        if chars.len() % 2 != 0 {
            continue
        }

        let mut is_invalid = true;

        let len = chars.len();
        let middle = len / 2;
        let mut left = 0;
        let mut right = middle;

        while left < middle && right < len {
            if chars[left] != chars[right] {
                is_invalid = false;
                break;
            }

            left += 1;
            right += 1;
        }

        if is_invalid {
            invalid_ids.push(num);
        }
    }
    // dbg!(&invalid_ids);
    invalid_ids
}

fn main() {
    let ranges = read_ranges(Path::new(INPUT_FILENAME));
    // dbg!(&ranges);

    let mut result = Vec::new();

    for range in ranges {
        let invalid_ids_for_range = find_invalid_ids_for_range(range);
        result.push(invalid_ids_for_range);
    }
    // dbg!(&result);

    let answer = result.iter().flat_map(|x: &Vec<u64>| x.iter() ).sum::<u64>();
    dbg!(&answer);
}
