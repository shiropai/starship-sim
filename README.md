# starship-sim

非官方的 Starship 全任務模擬器（起飛、熱分離、Super Heavy 返航捕捉、Ship 入軌與再入、Ship 捕捉）與 Raptor 引擎模擬器，在瀏覽器執行。

**非官方、依公開資料。與 SpaceX 無關，不代表其內部數據。**

規格書：Claude Doc「Starship 全任務模擬器 + Raptor 3 引擎模擬器 規格書」，匯出在 [`docs/SPEC.md`](docs/SPEC.md)。進度紀錄：[`docs/CHECKPOINTS.md`](docs/CHECKPOINTS.md)。

## 目前狀態（2026-12-19）

> **只整合了上升段。** 核心的 `Sim::step` 可以從 T−60 s 算到 Ship 關機入軌（C112、C138 第一段）：平移由推力、軸向氣動力、底部壓力與重力積分；姿態是指定值，不是算出來的；俯仰、加速度平台與關機速度取自 Flight 7（V2，類比），所以只報告、不算驗證。熱分離之後 Ship 以全程全推力（上限情境）依真空導引飛到關機，同樣只報告。助推器返回、Ship 滑行與再入、兩次捕捉還沒接上，各模組目前分別通過自己的測試；網頁可以從倒數播到 Ship 關機，顯示的數字只取自模擬核心（C41）。2026-12-05 的外部稽核與監督核對後，規格書 §16.9 新增 C88–C140：先修稽核器、無效測試與數學錯誤（P0），整合排在 C104–C112，高仿 3D 模型在 C120–C124。

<!-- generated:start (tools/checkpoint_overview.mjs) -->
- 共 140 個 checkpoint（規格書 rev 473 §16.9，C88–C140 為外部稽核、覆檢與 3D 流程重構新增；C51、C69、C70、C71、C103、C114、C118 已併入其他編號）：✅ 59 個（其中 19 個用到非正規或模擬數據），待補依據 13 個，進行中 31 個，只報告 1 個，其餘待做。最新數字以 `docs/CHECKPOINTS.md` 為準（C56 的稽核會核對）。
<!-- generated:end -->
- 已有：6DOF 剛體與 RK4、J2 重力、US1976 與 NRLMSISE-00 大氣、接觸模型、晃動與管路、燃燒表（NASA CEA／Cantera）、Raptor L0／L1 模型與校準、牛頓與稀薄流氣動（Wilmoth 1998 erf-log 橋接）、駐點熱流、導航 EKF、上升與再入導引、塔臂監控、25 個模擬感測器、確定性與效能測試。
- Raptor 3 動力平衡（MA-002、MA-004，⚠ 模型調整）：渦輪固定幾何、預燃室混合比逐工況求解；自我測試（C45）包含 109% 額定燃燒室壓力的全功率點。富燃設計渦輪入口溫度 1065.79 K（比 SSME 類比 1028.15 K 高 37.64 K，在 91.7 K 的類比不確定度內，標 simulated）。O/F 3.2、3.3 落在壓力迴路增益大於 1 的高壓分支；轉速動態分析（F-4）顯示兩個分支都穩定，L1 維持低壓分支。
- ⚠ 模型調整（超出合理性門檻，MA-004）：Raptor 3 模型的泵出口與預燃室壓力、泵功率、渦輪壓比超出參考引擎（SSME、RD-170）的合理範圍：LOX 泵出口／Pc 超出 24.6%、燃料泵 56.7%、富氧渦輪壓比 10.6%、富燃渦輪壓比 27.4%。以目前最接近的公開類比，模型引擎在 357 bar 下，預燃室壓力必須高於所有參考引擎才能閉合。真實 Raptor 在效率、冷卻夾套壓降、富燃渦輪溫度三者中，至少有一項優於這些類比。推力、流率與比衝不受影響。
- 模型限制（Raptor 3 動力平衡）：額定點距離無解只有 0.02 K，109% 點的迴路增益 0.999，功率裕度幾乎為零；若富燃氣體如 Astrium 燃氣產生器實測比平衡冷 7–24%，整張表內都沒有可閉合的設計點。動力平衡對類比數據很敏感，有更好的公開數據時，優先替換渦輪泵效率、冷卻夾套壓降、富燃溫度三項。
- 第一準則（2026-12-01）之後，凡沒有物理依據的數值都改為 `unverified`，依賴它們的 checkpoint 標「待補依據」，正逐項補上來源或推導（C75–C82）。

## 構型：只有 V3

- 模擬器只提供 **V3**（Super Heavy Block 3 + Ship V3，Raptor 3 / RVac 3，33 + 6 顆引擎；對應 Flight 12、13、15）。Nicholas 於 2026-12-04 決定。
- SpaceX 官方公布的 V3 數值（推力、乾重、尺寸）照用；缺的 V3 值由 V2 數據推估，標 `simulated`，畫面常駐「推估：由 V2 數據推算」標記與數量。
- V2（Block 2，Flight 7、8、10、11）的數據只在內部用於校準、驗證與推算，不出現在頁面上。`data/vehicle.yaml` 的 `configs` 保留兩組參數，預設 `v3`。
- Flight 13、15 是 V3 的留出驗證資料，不用來調任何參數（規格書 §16.6 A6）。

## 數據規則（第一準則）

所有模擬從實際的物理公式、環境與實驗數據出發，不得自創或不合理的假設。`data/vehicle.yaml` 等資料檔的每個數值都有 `status` 與 `kind`（physical／numerical），由測試 C03、C73、C86 稽核：

| status | 意思 |
|---|---|
| `sourced` | 有公開來源網址（優先 SpaceX、FAA、NASA NTRS、AIAA、期刊） |
| `derived` | 由物理公式推導，寫出公式與每個輸入 |
| `calibrated` | 模型對有來源的目標校準出來，附假設與依賴 |
| `analog` | 取自其他引擎或系統（例如 SSME、2019 年 Raptor），寫明參考系統、頁碼與相似性理由 |
| `unofficial` | 非正規來源（維基百科、媒體、社群），附網址、取得日期與逐項的搜尋紀錄 |
| `simulated` | 本專案以物理模型算出（例如 V3 由 V2 推估），附方法、輸入、不確定度與替換對象 |
| `unverified` | 真的找不到；程式不使用，畫面顯示 `--` |
| `design` | 只限數值設定（步長、表格節點），須附收斂或穩定性依據 |

- 非正規與模擬數據在畫面上一律醒目標註：首頁常駐「使用中的非正規／模擬數據」清單，完整清單在 `data/reports/flagged_values.json`。由這類值推導出的結果自動繼承標記。
- 模擬數據永遠不能當驗證參考；非正規數據只能做只報告的比對。
- 程式碼裡寫死的物理常數列在 `data/code_constants.yaml`，CI 會掃描，沒登錄的新常數會讓測試失敗。

## 結構

| 路徑 | 內容 |
|---|---|
| `core/` | Rust 物理核心（編譯為 WebAssembly） |
| `web/` | React + TypeScript 前端，模擬在 Web Worker 執行 |
| `data/` | 載具、引擎、飛行、感測器、再入、塔臂參數與報告，每項附狀態與來源 |
| `tests/checkpoints/` | 每個 checkpoint 的自動化測試（Rust、vitest、Playwright） |
| `tools/` | Python 離線工具（NASA CEA、Cantera、CoolProp）；`tools/regenerate_offline.py` 重跑並比對全部離線結果 |
| `cfd/` | SU2 網格與設定、CFD 結果 |
| `docs/` | 規格書匯出、設計決策、審查原文、checkpoint 紀錄 |

## 開發

需要 Rust（含 `wasm32-unknown-unknown` target）、wasm-pack、Node.js 22；離線工具需要 Python 3.13。

```bash
npm ci
npm run dev
```

```bash
cargo test --workspace --release
```

```bash
npx vitest run
```

```bash
npm run build && npx playwright test
```

```bash
python3 -m venv tools/.venv && tools/.venv/bin/pip install -r tools/requirements.txt && tools/.venv/bin/python -I tools/regenerate_offline.py
```

CI（`.github/workflows/ci.yml`）跑三個工作：Rust 測試、前端測試與三種瀏覽器的端對端測試、離線結果重新產生。checkpoint 要在該 commit 的 CI 全部通過後才打勾。

## 授權

程式碼以 MIT 授權釋出（見 [`LICENSE`](LICENSE)，Nicholas 於 2026-12-04 選定）。

MIT 授權只涵蓋本 repo 的程式碼與本專案自己產生的資料，以下不在範圍內，各依原權利人的條款：
- SpaceX 的名稱、商標、標誌、照片與影片（本專案非官方，與 SpaceX 無關，不使用 SpaceX 標誌）；
- 第三方文件與資料：NASA、FAA 文件、期刊論文、維基百科與媒體報導（`data/` 只引用數值並附來源）；
- 第三方程式庫依各自授權（例如 NASA CEA 為 Apache-2.0、CoolProp 為 MIT、Cantera 為 BSD-3-Clause）；
- 外部工具只以命令呼叫、不併入本 repo，清單見 [`docs/THIRD_PARTY.md`](docs/THIRD_PARTY.md)（例如 Sculta 為 GPL-3.0，只用於旋轉體 LOD，監督裁定 24）。

程式碼只參考或引用授權相容的開源專案（MIT、Apache-2.0、BSD），GPL／AGPL 專案只讀不抄（規格書 §16.8）。
