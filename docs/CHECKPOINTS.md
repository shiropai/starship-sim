# Checkpoint 紀錄

依規格書 §13.3。每列記錄通過日期、測試檔與結果。

| 編號 | 內容 | 狀態 | 測試 | 結果 |
|---|---|---|---|---|
| C01 | 建置：Rust 與前端編譯、跑測試 | ✅ 2026-11-30 | `tests/checkpoints/C01_build.rs`、`C01_build.test.ts` | cargo test、vitest 綠 |
| C02 | 快照通道：Worker 模擬時間傳到畫面 | ✅ 2026-11-30 | `tests/checkpoints/C02_snapshot_channel.e2e.ts` | SAB 模式，時間單調遞增 |
| C03 | 數據稽核：vehicle.yaml | ✅ 2026-11-30 | `tests/checkpoints/C03_data_audit.test.ts` | 0 錯誤；稽核器另有 8 個反例測試確認會擋下壞數據 |
| C04 | 積分器：真空自由落體 10 s | ✅ 2026-11-30 | `tests/checkpoints/C04_free_fall.rs` | 誤差 5.3e−11 m（門檻 1 mm） |
| C05 | 軌道守恆：圓軌道 100 圈 | ✅ 2026-11-30 | `tests/checkpoints/C05_orbit_conservation.rs` | ΔE/E 3.9e−14、Δh/h 1.9e−14（門檻 1e−4；步長 1 s） |
| C06 | J2 節點進動 | ✅ 2026-11-30 | `tests/checkpoints/C06_j2_precession.rs` | 與解析式差 0.39%（門檻 1%；10 天、148 次升交點） |
| C07 | 無力矩自旋剛體 | ✅ 2026-11-30 | `tests/checkpoints/C07_torque_free.rs` | ΔE、ΔL 約 5e−14（門檻 1e−6）；中間軸翻轉、長短軸穩定 |
| C08 | 變質量：真空無重力燃燒 | ✅ 2026-11-30 | `tests/checkpoints/C08_variable_mass.rs` | Δv 與 Tsiolkovsky 差 9e−13（門檻 1e−4） |
| C09 | 標準大氣 US1976 抽樣 | ✅ 2026-11-30 | `tests/checkpoints/C09_us1976.rs` | 20 個高度 × T/P/ρ，最大誤差 6.0e−5（門檻 1e−3）；參考值逐列抄自官方 Table I 掃描頁，附頁碼 |
| C10 | NRLMSISE-00 | ✅ 2026-11-30 | `tests/checkpoints/C10_nrlmsise00.rs` | 官方 17 個測試案例全部吻合：1–15 每個值與官方列印值差 ≤ 0.49 個末位（即四捨五入後完全相同）；16–17（3 小時 Ap 模式）差 ≤ 0.45 個末位；官方因單精度下溢印 0 的 100 km 異常氧，移植版回傳 < 單精度最小正規數 |
| C11 | 接觸模型：靜置與彈跳 | ✅ 2026-11-30 | `tests/checkpoints/C11_contact.rs` | 能量單步最大上升 1e−11 J（浮點雜訊）；0.1 ms 子步進穩定、1 ms 發散；需事件定位（決策 0002） |
| C20 | 晃動：圓柱貯箱一階頻率 | ✅ 2026-11-30 | `tests/checkpoints/C20_slosh_frequency.rs` | 時域等效單擺與 NASA SP-106 式 2.19 差 6.25e−8（即 1 mrad 振幅的非線性項 θ²/16），門檻 1%；ξ₁₁ 由 Bessel 級數算出 1.841183781，與 SP-106 表列 1.841 一致 |
| C21 | 供料管路壓降 | ✅ 2026-11-30 | `tests/checkpoints/C21_feedline_dp.rs` | 摩擦係數與 Colebrook 精確解差 8.8e−16（門檻 1%）；層流 64/Re 精確 |
| C22 | 低重力沉降判定 | ✅ 2026-11-30 | `tests/checkpoints/C22_settling.rs` | Bond 數門檻兩側正確切換，含遲滯帶（門檻為設計參數） |
| C23 | 燃燒表 CH₄/LOX | ✅ 2026-11-30 | `tests/checkpoints/C23_combustion_table.test.ts` | 70 個格點（O/F 2.6–4.4、Pc 50–350 bar），Cantera 與 NASA CEA v3 的燃氣溫度最大差 0.12%、分子量 0.044%（門檻 1%）。O/F 3.6、253 bar：T = 3,739 K（CEA）|
| C24 | L2 噴嘴：等熵面積–馬赫關係 | ✅ 2026-11-30 | `tests/checkpoints/C24_nozzle_area_mach.rs` | 反解與解析式差 2e−15（門檻 0.1%）；ε = 34.34 時 γ 為掃描值，真實 γ 待 C23 |
| C25 | L1 平衡：Raptor 3 海平面 100% 節流 | ✅ 2026-12-01 | `tests/checkpoints/C25_raptor_l1_balance.rs` | 推力 2,452.0 kN（目標 2,452 kN，S3；這是校正檢查：Pc 為 `calibrated` 344.19 bar）。全流量網路在此 Pc 閉合：OPB 670 bar／1,042 K、FPB 772 bar／1,041 K、主燃燒室 3,781 K，兩軸功率殘差 < 1e−15，質量守恆 < 1e−12。海平面 Isp 344.3 s、真空 363.1 s（模型推導值）。幾何、c* 效率、薄膜冷卻取自 FAA Appendix G（2019 年引擎）。補充：2019 工況質量流率 535.5 vs 525.0 kg/s（+2.0%）。決策 0004 |

## 待做（依賴或資料未到）

| 編號 | 內容 | 卡在哪裡 |
|---|---|---|
| C26 | Raptor 2 交叉驗證 | Isp 347 s 尚無一手來源（vehicle.yaml 標 unverified） |

## 新增（2026-11-30，使用者要求，規格書 §13.5）

| 編號 | 內容 | 通過標準 |
|---|---|---|
| C45 | Raptor 3 自我測試產生器 | 質量守恆 < 1e−9、渦輪與泵功率平衡 < 0.1%、推力隨節流單調 |
| C46 | Raptor 3 校準 | 擬合後與有來源目標差 ±3%；Raptor 2 留出驗證 ±3%；目標互相矛盾時報告並失敗 |
| C47 | 校準報告與回歸 | vehicle.yaml 更新即重跑；校準值超出物理範圍即失敗 |

## 新增（2026-12-01，使用者要求，規格書 §13.7）：載具感測器

| 編號 | 內容 | 通過標準 |
|---|---|---|
| C53 | 感測器目錄 `data/sensors.yaml`（≥ 20 個，Super Heavy 與 Ship 皆有） | 每筆有單位、位置、取樣率；有公開來源者附網址，其餘標 design |
| C54 | 感測器模型：真值 + 雜訊、延遲、量化 | 無雜訊時誤差 < 1e−12；雜訊統計在 95% 信賴區間；同種子逐位元重現 |
| C55 | 感測器檢視介面：任選感測器看數值與曲線 | Playwright 逐一選取全部感測器，皆顯示數值或 `--`；標示「模擬感測器」 |
