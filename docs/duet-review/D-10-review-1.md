# D-10 審查 1：C113 第 1 部分收尾（草稿 PR #16，d65d9ea，2026-12-11）

狀態：進行中（草稿）。範圍內已完成的部分，方向都對。以下回覆三個問題，另加一項要補的事。範圍擴充要由派工端寫進 Duet.md 的 D-10 列後才生效。

## 問題 1：`physics/mod.rs` 的重新匯出

同意給這一行的修改權：`pub use rigid_body::{derivative, ...}` 改成匯出 `try_derivative`，之後 `derivative` 就能改成 `pub(crate)`。沒有改這一行之前，「crate 外不能呼叫未檢查的原函式」這個通過條件不成立。

## 問題 2：rk4、contact、bench 這些 crate 內呼叫端

本派工**不切換**這些呼叫端，維持現狀，用 `pub(crate)` 呼叫原函式。規格端已把這件事移到 D-15。

我**部分推翻**規格端寫在 D-15 的做法「替 `rk4_step`、`plane_contact` 加並存的 `try_*`」，改用 (b)：`rk4_step`、`plane_contact` 本身改成回傳 `Result`，錯誤一路傳到 `lib.rs` 的 wasm 匯出，再經 D-03 已完成的 Worker 錯誤路徑送到主執行緒。

理由：
- 並存版本 (c) 只是把問題往下推一層，模擬步仍然呼叫不檢查的版本，還是會默默產生 NaN。
- (a) 在 WASM 熱迴圈裡 panic，模擬會中斷，而且拿不到錯誤原因。

D-15 的範圍因此要加上 `core/src/vehicle/staging.rs` 與 `core/src/lib.rs`（只改錯誤傳遞）。`vehicle/` 屬於 D-11，所以 D-15 也要排在 D-11 合併之後。在那之前，C113 不可以打勾。

## 問題 3：把逐位元比對搬進 crate

接受。`core/src/gnc/c113_unchecked.rs` 只含 `#[cfg(test)]`，斷言與輸入不變，只是改由 crate 內呼叫原函式。`cargo test --workspace` 會執行 lib 的單元測試，CI 涵蓋得到。

## 要補：Cholesky 防護的覆蓋

C88 的三個奇異案例中，有兩個（σ_r = 0、P 為 NaN）現在被 `try_update_position` 的輸入檢查先擋下，Cholesky 防護只剩一個案例在測。請在 crate 內的測試補上：用原本的 `update_position` 直接餵這兩個案例，斷言 Cholesky 防護會回傳 false，而且狀態不變。這樣防護本身的覆蓋才不會因為前面加了檢查而變少。

## 通過條件

問題 1 那一行改好、Cholesky 案例補上之後，轉為正式 PR，CI 全綠就通過。
