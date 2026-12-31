# 還沒看過的驗證資料：清單與放法（裁定 140 第 3 節，2027-01-01，製作端）

列這張表時只用程式印出檔名、欄位名和筆數，**沒有打開任何讀值**。

## 1. 放法（從現在起的新資料）
- 讀值放獨立的檔案，檔名含 `held-back`。第一行是註解：用途、哪一份裁定、什麼條件成立才能打開。
- 來源檔的那一筆只寫 `held_back: { file, sha256, points, unit, page }`，不寫讀值，也不寫含讀值的引文。
- 查來源只開來源檔；搜尋整個 `data/` 時排除 `*held-back*`。
- 打開的那個提交要在門檻與輸入的提交之後，訊息寫明是哪一份裁定允許的。
- 自動檢查：`tests/lint/held_back_data.test.ts`。失敗訊息只印檔名與紀錄名。

## 2. 舊資料裡可能還能當保留資料的
判斷方法：有沒有任何模型的檢查用到它。**有沒有人看過讀值，從檔名看不出來**；這些都是以前的製作端或研究端數位化或抄寫的，當時的人看過。2027-01-01 列這張表時沒有打開；製作端更早以前有沒有看過，查不到，所以不能保證。

| 資料 | 檔案 | 讀值在哪些欄位 | 可以用在 | 現在 |
|---|---|---|---|---|
| STS-5 瓦片溫度，WS134 | `data/reference/tps_validation/sts5_ws134_v09t9205_fig22a.yaml` | 數位化的點 | C132 | 只有資料本身的檢查用到 |
| STS-5 瓦片溫度，WS328 兩支 | 同資料夾 `sts5_ws328_v07t9704_fig17f.yaml`、`sts5_ws328_v07t9705_fig17b.yaml` | 數位化的點 | C132 | 同上 |
| 液態甲烷貯箱增壓氣體用量（靜置） | `data/reference/c134/sources.yaml` 的 `lch4_pressurant_static` | `values` | C134 | 同上 |
| 液態甲烷貯箱，晃動 | 同檔 `lch4_pressurant_slosh` | `values` | C134 | 同上 |
| 液氧貯箱，氦增壓（Centaur） | 同檔 `lox_helium_centaur` | `values` | C134 | 同上 |
| 液氫貯箱自增壓 | 同檔 `lh2_self_pressurization` | `values` | C134 | 同上 |
| 管路預冷的壓力突升 | 同檔 `line_cooldown_surge` | `values` | C134 | 同上 |
| 兩份塌縮係數彙整 | 同檔 `lch4_collapse_factor_compilation`、`lox_collapse_factor_compilation` | `values` | C134 | 同上；是二手彙整 |
| Saturn V 羽流誘導分離 | `data/reference/c131/sources.yaml` 的 `saturn_v_pifs_flight` | `values`、`derived`、`claims` | C131 | 同上 |
| 太空梭分離時羽流打在助推器上 | 同檔 `shuttle_staging_plume_on_booster` | 同上 | C131 | 同上 |

## 3. 不能再當保留資料的
- `data/reference/c109/sources.yaml` 的兩條 SSME 曲線：2027-01-01 看過（裁定 140）。
- `sts5_fs877_v09t9201_fig20a.yaml`：C132 比兩組導熱率時拿來當表面溫度的輸入。
- C108、C110、C127、C131（Stardust）、C133 的量測：已經比對過。

## 4. 另有更嚴規則的
飛行畫面讀出的 `data/reference/webcast/f11_…`、`f13_…`、`f15_…`，以及 `data/reference/flights/` 的第 8、11、13、15 次：照原來的規則，不在這裡放寬。第 16 次完全不看。

## 5. 請監督端定
第 2 節的舊資料要不要搬成 `held-back` 檔。建議只搬 `c134/sources.yaml` 的五筆量測和 STS-5 的三支：C134 與 C132 的通過條件明寫要和公開試驗比對，其他的沒有。搬的時候用程式搬，不印讀值。C134 那五筆的引文裡也有數字，要一起搬。
