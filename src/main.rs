use std::path::Path;

mod matrix_rank;
mod parse_pgm;

fn main() {
    let _path = Path::new("img/sample.pgm");
    let content = parse_pgm::pgm_p2(_path);
    let pixels_data: Vec<u8> = content.0;
    let width = content.1;
    let height = content.2;

    let mut matrix: Vec<Vec<u8>> = Vec::new();

    let step = width as usize;
    let mut start: usize = 0;
    let mut end: usize = step;

    for _ in 0..height {
        let matrix_tmp = pixels_data[start..end].to_vec();

        matrix.push(matrix_tmp);

        start += step;
        end += step;
    }

    // giải phóng dữ liệu biến trung gian
    drop(pixels_data);

    // debug
    for row in &matrix {
        println!("{:?}\n", row);
    }
    // end debug
}
