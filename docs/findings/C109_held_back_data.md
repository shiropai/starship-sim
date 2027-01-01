# 還沒看過的驗證資料：清單與放法（裁定 140 第 3 節，2027-01-01，製作端）

列這張表時只用程式印出檔名、欄位名和筆數，**沒有打開任何讀值**。

## 1. 放法（從現在起的新資料）
- 讀值放獨立的檔案，檔名含 `held-back`。第一行是註解：用途、哪一份裁定、什麼條件成立才能打開。
- 來源檔的那一筆只寫 `held_back: { file, sha256, points, unit, page }`，不寫讀值，也不寫含讀值的引文。
- 查來源只開來源檔；搜尋整個 `data/` 時排除 `*held-back*`。
- **看差異也一律排除 `*held-back*`**，包括測試檔：`git diff A B -- . ':(exclude,glob)**/*held-back*'`（裁定 142）。
- 打開的那個提交要在門檻與輸入的提交之後，訊息寫明是哪一份裁定允許的。
- 自動檢查：`tests/lint/held_back_data.test.ts`。來源檔的那一筆**任何一層都只能有清單上的欄位**；數字只能出現在頁碼、檔案大小與試驗條件（名稱要以 `condition_` 開頭，含單位與頁碼）。失敗訊息只印檔名、紀錄名與欄位名。
- 需要用到讀值的檢查，檔名也含 `held-back`，失敗時只說「有一條沒過」，不印讀值（`tests/lint/heldBack.ts`）。
- 抓不到的：把讀值假稱為試驗條件、寫在註解裡、寫在別的檔案裡，以及有沒有人看過。
- **報告只能寫「不能確定沒有人看過」，不可以寫「盲測」**：讀值在 git 歷史裡，以前有沒有人看過查不到。

## 2. 已經搬開的（裁定 141 第 5 節，2027-01-01）
用程式搬，搬前後逐欄相同；過程沒有打開讀值，**除了一個數**：第一次改測試時，舊測試的標題印出 STS-5 V07T9705 的「報告寫的最高溫」，製作端看到了。處理（裁定 142 定案）：
- V07T9705 的最高溫以後不能當驗證，也不能拿來定輸入或門檻；整條曲線只能並列，旁邊寫「最高溫先看過」。
- V09T9205 與 V07T9704 仍然保留。但 V07T9704 和 V07T9705 在同一塊瓦片位置（WS328），兩支有關聯，**不算完全獨立**。**C132 的驗證以 V09T9205 為主。**

**C134：監督端看過部分讀值**（裁定 142，2027-01-01）。監督端比對差異時印出了 `c134_sources.held-back.test.ts`，看到甲烷、液氧、液氫試驗的部分讀值與比例。所以：
- C134 的模型、輸入與門檻由製作端先寫理由並提交；監督端不提數字，也不建議改大或改小，只查來源和推導。
- 製作端不打開那個測試檔，也不向監督端問讀值。
- C134 的報告要寫「監督端在定門檻之前看過部分讀值」。

| 資料 | 來源檔 | 讀值檔（同資料夾） | 用在 | 不要打開的其他檔案 |
|---|---|---|---|---|
| STS-5 瓦片溫度 V09T9205、V07T9704、V07T9705 | `data/reference/tps_validation/sts5_ws*.yaml` 三個 | 同名加 `.held-back` | C132 | `docs/gemini/deliverables/G-28_C132_tps_properties.md`、`docs/gemini-review/G-28-review-1.md`、`docs/duet-review/D-47-review-1.md`、`data/reference/tps_validation/README.md`、`tools/c132_digitize_yaml.py`、`tools/c132_digitize_gong1987.py` |
| 液態甲烷貯箱增壓（靜置、晃動） | `data/reference/c134/sources.yaml` | `lch4_pressurant_static`、`lch4_pressurant_slosh` 加 `.held-back.yaml` | C134 | `docs/duet-review/D-55-review-1.md` |
| 同一批甲烷試驗的塌縮係數（第二份報告） | 同上 | `lch4_collapse_factor_compilation.held-back.yaml` | C134 | 同上 |
| 液氧貯箱、氦增壓（Centaur），與同一批試驗的塌縮係數 | 同上 | `lox_helium_centaur`、`lox_collapse_factor_compilation` 加 `.held-back.yaml` | C134 | 同上 |
| 液氫貯箱自增壓 | 同上 | `lh2_self_pressurization.held-back.yaml` | C134 | 同上 |
| 管路預冷的壓力突升 | 同上 | `line_cooldown_surge.held-back.yaml` | C134 | 同上，另加 `docs/gemini/deliverables/G-35_C134_feedline_pressure_drop.md` |

- 兩份塌縮係數彙整也搬了：程式查到它們引用的就是上面甲烷與 Centaur 的同一份試驗報告。
- 「不要打開的其他檔案」是用報告編號與測點編號找的，加上比對讀值是否成批出現在別的檔案（只印檔名與個數）。成批相同的只有大型的數列檔，看起來是巧合，沒有逐一確認。
- 重跑 `tools/c132_digitize_*` 會把讀值寫回來源檔的名字，要再搬一次；檢查會因為 `held-back` 檔沒有紀錄而失敗。這兩支的雜湊寫在五個資料檔裡，所以沒有改它們。

**沒有搬**：`data/reference/c131/sources.yaml` 的 `saturn_v_pifs_flight` 與 `shuttle_staging_plume_on_booster`。規格沒有要求比對，審查文件也提過內容；以後不可以說沒看過。

## 3. 不能再當保留資料的
- `data/reference/c109/sources.yaml` 的兩條 SSME 曲線：2027-01-01 看過（裁定 140）。
- `sts5_fs877_v09t9201_fig20a.yaml`：C132 比兩組導熱率時拿來當表面溫度的輸入。
- C108、C110、C127、C131（Stardust）、C133 的量測：已經比對過。

## 4. 另有更嚴規則的
飛行畫面讀出的 `data/reference/webcast/f11_…`、`f13_…`、`f15_…`，以及 `data/reference/flights/` 的第 8、11、13、15 次：照原來的規則，不在這裡放寬。第 16 次完全不看。
