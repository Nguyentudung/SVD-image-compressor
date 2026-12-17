use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn main() {
    let _path = Path::new("img/sample.pgm");
    let image_infor = File::open(_path)
        .unwrap_or_else(|err| panic!("Không tìm thấy file ở {}: {err}", _path.display()));
    let reader = BufReader::new(image_infor);
    let mut lines = reader.lines();

    let mut index = 1;
    let mut width = 0;
    let mut height = 0;
    for line in lines.by_ref() {
        let line = line.unwrap();

        if index == 2 {
            let mut dimensions = line.split_whitespace();

            width = dimensions.next().unwrap().parse().unwrap();
            height = dimensions.next().unwrap().parse().unwrap();

            break;
        }
        index += 1;
    }

    // debug
    println!("{} {}", width, height);
    // end debug

    let pixels_data: Vec<u32> = lines
        .skip(1)
        .flat_map(|line| {
            line.unwrap()
                .split_whitespace()
                .map(|value| value.parse::<u32>().unwrap())
                .collect::<Vec<u32>>()
        })
        .collect();

    // debug
    println!("{:?}", pixels_data);
    // end debug

    let mut matrix: Vec<Vec<u32>> = Vec::new();

    let mut start = 0;
    let mut end = width;

    for _ in 0..height {
        let matrix_tmp = pixels_data[start..end].to_vec();

        matrix.push(matrix_tmp);

        start += width;
        end += width;
    }

    // debug
    for i in 0..height {
        println!("{:?}\n", matrix[i]);
    }
    // end debug
}
