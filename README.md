# SVD Image Compressor

Dự án nén ảnh bằng phương pháp SVD.

## Tác giả

Nguyễn Tư Dũng, Lê Văn Thành

## Công thức sử dụng

Công thức tổng quát:

$$
A = U\Sigma V^T
$$

Trong đó:

- $A$: Ma trận ban đầu.
- $U$: Ma trận chứa các vector suy biến trái.
- $\Sigma$: Ma trận đường chéo chứa các giá trị suy biến.
- $V^T$: Chuyển vị của ma trận chứa các vector suy biến phải.

Các giá trị suy biến được tính từ trị riêng của $A^TA$:

$$
\sigma_i = \sqrt{\lambda_i}
$$

Trong đó $\lambda_i$ là các trị riêng không âm của $A^TA$.

## Tính chất

- Với mọi ma trận thực $A$, cả hai tích $A^TA$ và $AA^T$ đều là ma trận đối xứng:

$$
(A^TA)^T = A^TA
$$

$$
(AA^T)^T = AA^T
$$

- Ma trận trực giao $Q$ có ma trận nghịch đảo bằng ma trận chuyển vị:

$$
Q^{-1} = Q^T
$$

- Nếu $A$ là một ma trận thực thì hạng của $A$, $A^TA$, $AA^T$ và $A^T$ bằng nhau:

$$
\operatorname{rank}(A^TA)
=
\operatorname{rank}(AA^T)
=
\operatorname{rank}(A)
=
\operatorname{rank}(A^T)
$$

(Tham khảo mục tính chất trong trang [Wikipedia - Hạng (đại số tuyến tính)](https://vi.wikipedia.org/wiki/H%E1%BA%A1ng_(%C4%91%E1%BA%A1i_s%E1%BB%91_tuy%E1%BA%BFn_t%C3%ADnh))).

## Hình minh họa

![Hình minh họa](docs/svd.png)

## Ý tưởng

Với ma trận $A$ gốc kích thước $m \times n$, khi tính ma trận Gram:

- Nếu $m \le n$, chọn ma trận Gram = $AA^T$ (kích thước $m \times m$).
- Nếu $m > n$, chọn ma trận Gram = $A^TA$ (kích thước $n \times n$).

**Lý do**: $AA^T$ có kích thước $m \times m$, còn $A^TA$ có kích thước $n \times n$. Chọn ma trận có số chiều nhỏ hơn sẽ giảm khối lượng tính toán trị riêng sau này.

[phương pháp lăp Jacobi](https://en.wikipedia.org/wiki/Jacobi_method)

**Phương pháp lặp Jacobi**:

- Tìm phần tử ngoài đường chéo có giá trị tuyệt đối lớn nhất $a_{pq}$.
- Tính các tham số quay:

$$
\tau = \frac{a_{qq}-a_{pp}}{2a_{pq}}
$$

$$
t = \frac{\operatorname{sign}(\tau)}
{|\tau|+\sqrt{1+\tau^2}}
$$

$$
c = \frac{1}{\sqrt{1+t^2}}, \quad s=tc
$$

- Tạo ma trận quay Jacobi $J$ và thực hiện phép biến đổi:

$$
G_{k+1}=J^TG_kJ
$$

- Cập nhật ma trận vector riêng:

$$
V_{k+1}=V_kJ
$$

- Lặp lại cho đến khi các phần tử ngoài đường chéo nhỏ hơn sai số cho phép $\varepsilon$.

Khi hội tụ, ma trận Gram trở thành ma trận đường chéo, các phần tử trên đường chéo là trị riêng và các cột của $V$ là các vector riêng tương ứng.

## Tài liệu tham khảo

- [Machine learning cơ bản - SVD](https://machinelearningcoban.com/2017/06/07/svd/)
- [Wikipedia - Hạng (đại số tuyến tính)](https://vi.wikipedia.org/wiki/H%E1%BA%A1ng_(%C4%91%E1%BA%A1i_s%E1%BB%91_tuy%E1%BA%BFn_t%C3%ADnh))
- [Wikipedia - Ma trận Gram](https://en.wikipedia.org/wiki/Gram_matrix)
- [Wikipedia - Phương pháp Jacobi](https://en.wikipedia.org/wiki/Jacobi_method)
- [TU Delft - Singular Value Decomposition](https://interactivetextbooks.tudelft.nl/linear-algebra/Chapter8/SingularValueDecomp.html)

## Nguồn ảnh mẫu

- [Machine learning cơ bản - SVD](https://machinelearningcoban.com/2017/06/07/svd/)
- https://www.pexels.com/vi-vn/anh/thanh-ph-m-c-newyork-ki-n-truc-12303603/