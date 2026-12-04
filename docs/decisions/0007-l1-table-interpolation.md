# 0007 L1 燃燒表改用單調三次內插（第一個模型調整，規則 9）

日期：2026-12-04

## 未達標的項目
C82 第 1 部分：L0 表（由 L1 產生）的節點數收斂。判準在第一次執行前就定好：每次節點加倍都要觀測到二階收斂（1.7–2.3）。結果 7→13、13→25、25→49 的觀測階數為 1.69、1.51、0.18，誤差停在約 3.5e−6（紀錄：docs/findings/C82_l0_node_convergence.rs.txt）。

## 原因
L1 模型以雙線性內插查 NASA CEA／Cantera 的燃燒與預燃室表（O/F × Pc）。雙線性內插在每個表格節點有斜率不連續，L0 在節流方向取樣時碰到這些折點，誤差就不再隨節點變密而下降。

## 調整
core/src/raptor/l1.rs 的表格查詢改為張量積單調三次內插（PCHIP；斜率依 Fritsch & Carlson 1980，內部節點用 Fritsch & Butland 1984 的加權調和平均）。表格數值本身不變，只改節點之間的內插方式。

## 物理理由與來源
- 平衡化學算出的 c*、溫度、CF、γ 是 O/F 與 Pc 的平滑函數；斜率不連續是內插造成的人為產物，不是物理。
- 單調三次內插在每個節點仍等於表格值，不產生表中沒有的極值（不會多出不存在的峰值溫度或 c*）。
- 來源：F. N. Fritsch, R. E. Carlson, Monotone Piecewise Cubic Interpolation, SIAM J. Numer. Anal. 17(2), 238–246 (1980)；F. N. Fritsch, J. Butland, A Method for Constructing Local Monotone Piecewise Cubic Interpolants, SIAM J. Sci. Stat. Comput. 5(2), 300–304 (1984)。

## 守恆與留出資料
- 守恆：L1 網路的質量與功率平衡不受內插方式影響（C45 仍要求質量殘差 < 1e−9、功率 < 0.1%）。
- 沒有使用任何留出資料：判定只用 C82 的數值收斂，與飛行或 FAA 數據無關。

## 影響
- 重新校準：Raptor 3 Pc 356.951 → 356.952 bar，RVac 3 擴張比 81.571 → 81.567，Raptor 2 Pc 329.780 → 329.780 bar（第 7 位），RVac 2 擴張比 117.975 → 117.969。
- C26 質量流率仍為 +2.00%（四位數不變）。
- C82 依原判準重跑：觀測階數 1.85、1.83、1.96，通過。
- 用到 L1 表的 checkpoint：C25、C26、C27、C45、C46、C47、C82、C84，打勾時標「✅（含模型調整）」。
