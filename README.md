# SVD Image Compressor

dự án nén ảnh bằng phương pháp SVD

## Tác giả
Lê Văn Thành, Nguyễn Tư Dũng

## Công thức sử dụng

Công thức tổng quát:
$$
A = U\Sigma V^T
$$

Trong đó:

- $A$ : Ma trận ban đầu
- $U$ : Ma trận chứa các vector suy biến trái
- $\Sigma$ : Ma trận đường chéo chứa các giá trị suy biến
- $V^T$ : Chuyển vị của ma trận chứa các vector suy biến phải


## Tính chất

- Với mọi ma trận thực $A$, cả hai tích $A^TA$ và $AA^T$ đều luôn là ma trận đối xứng.

- ma trận nghịch đảo của Q chính bằng ma trận trực giao của chính nó:
$$
Q^{-1} = Q^T
$$

- Nếu $A$ là một ma trận trên [trường số thực](https://vi.wikipedia.org/wiki/S%E1%BB%91_th%E1%BB%B1c) thì rank của $A$ và rank của [ma trận Gram](https://en.wikipedia.org/wiki/Gram_matrix) tương ứng là bằng nhau. Do đó, đối với ma trận thực
$$
\operatorname{rank}(A^T A) = \operatorname{rank}(A A^T) = \operatorname{rank}(A) = \operatorname{rank}(A^T)
$$
(trích dẫn trong trang [wikipedia](https://vi.wikipedia.org/wiki/H%E1%BA%A1ng_(%C4%91%E1%BA%A1i_s%E1%BB%91_tuy%E1%BA%BFn_t%C3%ADnh)) ở mục tính chất ý thứ 2 từ dưới lên trên)

## Hình minh họa
![Hình minh họa](docs/svd.png)

## Tài liệu tham khảo

https://machinelearningcoban.com/2017/06/07/svd/

[wikipedia đại số tuyến tính](https://vi.wikipedia.org/wiki/H%E1%BA%A1ng_(%C4%91%E1%BA%A1i_s%E1%BB%91_tuy%E1%BA%BFn_t%C3%ADnh))

## Nguồn ảnh mẫu

https://machinelearningcoban.com/2017/06/07/svd/

https://www.pexels.com/vi-vn/anh/thanh-ph-m-c-newyork-ki-n-truc-12303603/