use std::io::{BufRead, BufReader};
use std::{fs::File, path::Path};

pub fn pgm_p2(_path: &Path) -> (Vec<u8>, usize, usize) {
    let image_infor = File::open(_path)
        .unwrap_or_else(|err| panic!("Không tìm thấy file ở {}: {err}", _path.display()));
    let reader = BufReader::new(image_infor);
    let mut lines = reader.lines();

    let mut index = 1;
    let mut width: usize = 0;
    let mut height: usize = 0;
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
    // println!("{} {}", width, height);
    // end debug

    let pixels_data: Vec<u8> = lines
        .skip(1)
        .flat_map(|line| {
            line.unwrap()
                .split_whitespace()
                .map(|value| value.parse::<u8>().unwrap())
                .collect::<Vec<u8>>()
        })
        .collect();

    // debug
    // println!("{:?}", pixels_data);
    // end debug

    (pixels_data, width, height)
}
