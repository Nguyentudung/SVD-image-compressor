pub fn transpose_matrix(matrix: &Vec<Vec<u8>>, m: usize, n: usize) -> Vec<Vec<u8>> {
    let mut transpose_matrix = vec![vec![0u8; m]; n];

    for i in 0..n {
        for j in 0..m {
            transpose_matrix[i][j] = matrix[j][i];
        }
    }

    transpose_matrix
}

pub fn multiply_matrices(
    matrix: &Vec<Vec<u8>>,
    transpose_matrix: Vec<Vec<u8>>,
    m: usize,
    n: usize,
) -> Vec<Vec<u64>> {
    // m luôn là giá trị bé
    let mut gram_matrix = vec![vec![0u64; m]; m];

    let mut total: u64 = 0;
    for i in 0..m {
        for j in 0..m {
            for k in 0..n {
                total += (matrix[i][k] as u64) * (transpose_matrix[k][j] as u64);
            }

            gram_matrix[i][j] = total;
            total = 0;
        }
    }

    gram_matrix
}

// từng pixel của ảnh có giá trị 0 -> 255 khi nhân ma trận giá trị từ 0 -> 255 bình
// u8 -> u64 mới đủ chứa
pub fn gram_matrix(matrix: Vec<Vec<u8>>, m: usize, n: usize) -> Vec<Vec<u64>> {
    let transpose_matrix = transpose_matrix(&matrix, m, n);

    // debug
    for row in &transpose_matrix {
        println!("{:?}\n", row);
    }
    // end degug

    if m <= n {
        let gram_matrix = multiply_matrices(&matrix, transpose_matrix, m, n);
        gram_matrix
    } else {
        let gram_matrix = multiply_matrices(&transpose_matrix, matrix, n, m);
        gram_matrix
    }
}
