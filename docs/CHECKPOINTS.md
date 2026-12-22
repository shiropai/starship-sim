# Checkpoint 紀錄

依規格書 §13.3。每列記錄通過日期、測試檔與結果。只有該 commit 的 CI 所有工作都通過，才能標 ✅（規格書 §16.5 第 8 點，程式審查 8 R8-1）。

<!-- overview:begin (tools/checkpoint_overview.mjs) -->
## 總覽

更新：2026-12-22，規格書 rev 473，共 140 個。本節由 `node tools/checkpoint_overview.mjs` 產生，不要手改。

| 狀態 | 數量 | 編號 |
|---|---|---|
| ✅ 通過 | 59 | C01、C02、C03、C04、C05、C06、C07、C08、C09、C10、C11、C12、C13、C14、C15、C16、C17、C18、C19、C21、C22、C24、C25、C26、C27、C29、C30、C42、C45、C46、C47、C48、C49、C52、C56、C58、C59、C60、C73、C74、C75、C78、C81、C83、C84、C85、C86、C87、C88、C89、C90、C91、C94、C95、C96、C97、C102、C112、C130 |
| 進行中 | 31 | C39、C41、C44、C62、C63、C76、C77、C79、C80、C82、C92、C93、C98、C99、C100、C101、C104、C105、C107、C108、C113、C115、C116、C126、C127、C129、C132、C133、C137、C138、C140 |
| 待補依據 | 13 | C20、C23、C32、C50、C53、C54、C57、C61、C64、C65、C66、C67、C68 |
| 只報告 | 1 | C28 |
| 待做 | 29 | C31、C33、C34、C35、C36、C37、C38、C40、C43、C55、C72、C106、C109、C110、C111、C117、C119、C120、C121、C122、C123、C124、C125、C128、C131、C134、C135、C136、C139 |
| 卡住 | 0 | 無 |
| 併入其他編號 | 7 | C51、C69、C70、C71、C103、C114、C118 |

進行中、待補依據與只報告的項目，對應的 Duet 派工（狀態取自 Duet.md）：

| 狀態 | 編號 | 已合併 | 未合併 |
|---|---|---|---|
| 待補依據 | C20 | D-70 | 無 |
| 待補依據 | C23 | 無 | 無 |
| 只報告 | C28 | 無 | 無 |
| 待補依據 | C32 | 無 | 無 |
| 進行中 | C39 | 無 | 無 |
| 進行中 | C41 | 無 | 無 |
| 進行中 | C44 | D-77 | D-107（退回）、D-110（通過（7282c8c，Nicholas 12/22 已同意，等已核准批次之後、CI 綠後合併））、D-111（待前置合併） |
| 待補依據 | C50 | 無 | 無 |
| 待補依據 | C53 | 無 | 無 |
| 待補依據 | C54 | 無 | 無 |
| 待補依據 | C57 | 無 | 無 |
| 待補依據 | C61 | 無 | 無 |
| 進行中 | C62 | D-60、D-84 | 無 |
| 進行中 | C63 | 無 | 無 |
| 待補依據 | C64 | D-62 | 無 |
| 待補依據 | C65 | 無 | 無 |
| 待補依據 | C66 | 無 | 無 |
| 待補依據 | C67 | 無 | 無 |
| 待補依據 | C68 | 無 | 無 |
| 進行中 | C76 | D-51、D-81、D-82、D-93、D-97、D-104 | 無 |
| 進行中 | C77 | D-41 | 無 |
| 進行中 | C79 | D-22、D-23 | D-83（通過（362efac，CI 綠後合併）） |
| 進行中 | C80 | D-14 | 無 |
| 進行中 | C82 | 無 | 無 |
| 進行中 | C92 | 無 | D-15（退回（9bfb5e2：內容正確，補 wasm 例外測試並在 #140 之後併入 main，之後只比對差異）） |
| 進行中 | C93 | D-03、D-94 | 無 |
| 進行中 | C98 | D-09、D-86、D-105 | 無 |
| 進行中 | C99 | 無 | 無 |
| 進行中 | C100 | D-21、D-93 | 無 |
| 進行中 | C101 | D-12、D-29、D-42、D-95、D-98 | 無 |
| 進行中 | C104 | D-01 | D-74（已派發） |
| 進行中 | C105 | D-16、D-18、D-39、D-72、D-85、D-86、D-97、D-104、D-105、D-106、D-112 | D-108（通過（c8b4018，Nicholas 12/22 已同意，等已核准批次之後、CI 綠後合併））、D-110（通過（7282c8c，Nicholas 12/22 已同意，等已核准批次之後、CI 綠後合併））、D-111（待前置合併） |
| 進行中 | C107 | 無 | 無 |
| 進行中 | C108 | D-13、D-46、D-71、D-90、D-100 | D-28（通過（5b80e24，CI 綠後合併）） |
| 進行中 | C113 | D-06、D-08、D-10、D-11、D-24、D-31、D-65、D-66、D-67、D-68、D-69 | 無 |
| 進行中 | C115 | 無 | D-50（已派發） |
| 進行中 | C116 | D-58 | D-57（已派發） |
| 進行中 | C126 | D-20、D-48、D-64 | D-37（已派發） |
| 進行中 | C127 | D-36、D-89 | D-49（通過（640fdb4，CI 綠後合併））、D-109（通過（20c6252，Nicholas 12/22 已同意，等 D-49 合併後 CI 綠）） |
| 進行中 | C129 | D-02、D-04、D-19、D-30、D-38、D-101 | D-102（通過） |
| 進行中 | C132 | D-47 | D-25（已派發） |
| 進行中 | C133 | D-52、D-76、D-91、D-103 | 無 |
| 進行中 | C137 | D-17、D-73 | D-96（通過（f6be9e1；等 D-83 合併後併入 main、CI 全綠、Nicholas 同意）） |
| 進行中 | C138 | 無 | 無 |
| 進行中 | C140 | D-22 | D-83（通過（362efac，CI 綠後合併）） |

<!-- overview:end -->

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
| C20 | 晃動：圓柱貯箱一階頻率 | 待補依據（規格書 §16.9：循環驗證，等 C129）（原 ✅ 2026-11-30） | `tests/checkpoints/C20_slosh_frequency.rs` | 時域等效單擺與 NASA SP-106 式 2.19 差 6.25e−8（即 1 mrad 振幅的非線性項 θ²/16），門檻 1%；ξ₁₁ 由 Bessel 級數算出 1.841183781，與 SP-106 表列 1.841 一致 原測試以 L = g/ω² 建單擺再量 ω，屬循環驗證（外部稽核 §4.2、監督核對 #24）；D-02、D-70 已改用獨立參考值並合併。C91（側向項）也已通過。尚待 C129 完成後，由監督判定是否重新打勾。 |
| C21 | 供料管路壓降 | ✅ 2026-12-05（C80 補齊依據：Re 1200 取自 NASA SP-125 p.283；CI 全綠於 a9beaac） | `tests/checkpoints/C21_feedline_dp.rs` | 摩擦係數與 Colebrook 精確解差 8.8e−16（門檻 1%）；層流 64/Re 精確 |
| C22 | 低重力沉降判定 | ✅ 2026-12-04（C80 補齊依據；CI 全綠於 3952b27） | `tests/checkpoints/C22_settling.rs` | Bond 數門檻兩側正確切換，含遲滯帶（門檻為設計參數）。審查 10 R10-2（2026-12-05）：噴泉區（We ≥ 4）判「沉降未驗證」，`SettlingLog` 只在已沉降時放行，其餘列入報告（`c22_geyser_regime_is_reported_unverified`）；Sumner 1978（NTRS 19780021464）只延伸到 We 4–10，Starship 尺寸貯箱的 We 為 27–2.7×10⁴，不適用（docs/findings/R10-2_geyser_settling.md） |
| C23 | 燃燒表 CH₄/LOX | 待補依據（第一準則，審查 4 R4-1(2)：推進劑入口溫度未公開；由 C99 補齊（C75 已完成；規格 rev 353 改由 C99 的類比重建補依據）；原 ✅ 2026-11-30） | `tests/checkpoints/C23_combustion_table.test.ts` | 70 個格點（O/F 2.6–4.4、Pc 50–350 bar），Cantera 與 NASA CEA v3 的燃氣溫度最大差 0.12%、分子量 0.044%（門檻 1%）。O/F 3.6、253 bar：T = 3,739 K（CEA）|
| C24 | L2 噴嘴：等熵面積–馬赫關係 | ✅ 2026-11-30 | `tests/checkpoints/C24_nozzle_area_mach.rs` | 反解與解析式差 2e−15（門檻 0.1%）；ε = 34.34 時 γ 為掃描值，真實 γ 待 C23 |
| C25 | L1 平衡：Raptor 3 海平面 100% 節流 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，C75 補齊依據；CI 全綠於 6f7930d；審查 11 起改在設計點檢查，讀模擬的富燃設計溫度） | `tests/checkpoints/C25_raptor_l1_balance.rs` | **求解器收斂（校正檢查，非驗證）**：校準後推力與 2,452 kN 差 −1.4e−10（門檻 1e−6；監督審查 1 起不再寫 ±3%，因為這只是重現擬合）。全流量網路在 Pc 356.95 bar、MA-002 設計點閉合（審查 11 R11-1：在 design_turbines 的解上檢查）：OPB 1,146.2 bar／932 K、FPB 1,167.7 bar／1,160 K、主燃燒室 3,786 K，兩軸功率殘差 < 3e−15，質量守恆 < 1e−12。模型推導 Isp：海平面 332.1 s、真空 350.2 s。幾何、c* 效率、薄膜冷卻取自 FAA Appendix G（2019 年引擎）。決策 0004 |
| C57 | 噴嘴改用 C23 燃燒表的 γ | 待補依據（第一準則，審查 4 R4-1(2)：推進劑入口溫度未公開；由 C99 補齊（C75 已完成；規格 rev 353 改由 C99 的類比重建補依據）；原 ✅ 2026-12-01） | `tests/checkpoints/C57_nozzle_chamber_gamma.rs` | γ 取自 C23（NASA CEA γ_s，產生器 tools/chamber_gamma_to_rust.py），70 個格點與 C23 檔逐位元相同；用表中 γ 解噴嘴，與解析式差 9.3e−15（門檻 1e−6）；O/F 3.6、253 bar：γ_s = 1.1345、出口馬赫 3.80；表外不外插 |
| C26 | 獨立工況驗證：2019 FAA 引擎（使用者 12/1 選方案 1） | ✅（含模型調整） 2026-12-01（MA-001：L1 表改單調三次內插，ṁ 仍 +2.00%） | `tests/checkpoints/C26_raptor_2019_flow.rs` | 輸入公開的 Pc 253 bar、喉部、c* 效率（FAA Appendix G），預測質量流率 535.5 kg/s，FAA 報告推得 525.0 kg/s，差 +2.0%（門檻 ±3%）。沒有用到任何校準值。原定義（Raptor 2 230 tf）因 Raptor 2 壓力與喉部未公開會變成循環論證，故依使用者選擇改用此定義。審查 4 R4-1(2)：推進劑入口溫度未公開（過冷），從沸點到三相點的理想 c* 只差 −0.20%（CoolProp＋Cantera，data/reports/subcooling_cstar.json），遠小於 ±3% 門檻，C26 維持打勾。+2.0% 的調查（監督審查 1，P2-1；決策 0006）：報告的 Pc 是噴注面壓力，模型當成噴嘴入口滯止壓力；收縮比 2–5 的 Rayleigh 總壓損失讓修正後殘差落在 −3.0%～+1.2%，收縮比約 3 時幾乎為 0，但收縮比未公開，不拿來調模型。報告另有未標示海平面或真空的比衝 349.6 s：模型海平面 336.9 s（−3.6%）、真空 362.5 s（+3.7%），只列出不設門檻 |
| C58 | 模型推導值寫明前提 | ✅ 2026-12-01 | `tests/checkpoints/C58_assumptions.test.ts`、`C58_assumptions.e2e.ts` | 稽核器新規則：每個 calibrated 值必須有 assumptions（文字＋依賴的參數路徑），3 個反例都會被擋下；Pc 列出前提（12/1 時為 344.2 bar；2026-12-05 現值 356.95 bar），第一項即「Raptor 3 喉部 = 2019 FAA 引擎喉部」。引擎台顯示校準 Pc（現值 356.95 bar）、標「校準值（模型推導，非實測）」並列出前提；未公開的 Isp 顯示 --；Playwright 無障礙結構快照比對通過 |
| C47 | 校準報告與回歸 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，C75 補齊依據；CI 全綠於 6f7930d） | `tests/checkpoints/C47_calibration_report.rs` | 每個 calibrated 值都有已註冊的校準器；重跑須重現儲存值（≤ 1e−6）、落在物理範圍內、**求解器收斂殘差 ≤ 1e−6**（監督審查 1 起由 ±3% 收緊）。報告 docs/calibration-report.md 必須與重新產生的一致；喉部改 1% 而不重新校準 → 失敗 |
| C27 | L0 表一致性 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，C75 補齊依據；CI 全綠於 6f7930d） | `tests/checkpoints/C27_l0_table.rs` | L0 表在啟動時由 L1 產生（25 節點、節流 40–100%，皆為 design）。49 個節流點 × 3 個背壓（真空、半大氣壓、海平面），L0 與直接 L1 解的推力最大差 2.49e−6、流量 4.75e−6（門檻 0.5%；2026-12-05 值）。L1 網路在整個區間都能閉合；表外不外插。注意：海平面 40% 節流（905 kN）未檢查噴流分離 |
| C45 | Raptor 3 自我測試產生器 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-04，CI 全綠於 60e993e；冷卻壓降偏差未量化） | `tests/checkpoints/C45_raptor_selftest.rs`, `tests/checkpoints/C45_full_power_level.e2e.ts` | 自動產生 60 個案例（裁定 3 加入全功率點）：節流掃描 13、海平面→真空背壓 11、O/F 3.2–4.0 共 9、準靜態啟動與關機斜坡各 13（設定皆為 design）。全部經 L1 網路求解：質量守恆最大殘差 1.1e−15（門檻 1e−9）、兩軸功率平衡 3.8e−15（門檻 0.1%）、推力隨節流單調上升、隨背壓單調下降。故意弄壞的引擎（OPB O/F 1）會被抓到。啟動／關機的暫態動力學屬於 C37，這裡是準靜態。MA-002（2026-12-04，監督者裁定）：效率改 SP-8107、渦輪固定幾何、預燃室混合比逐工況求解；59 個案例全部平衡，審查 9：兩個渦輪溫度上限都沒有來源（unverified），所以不判任何案例不可運轉，只報告與參考值的差（O/F 3.2–3.5 比已展示的 932 K 高 19–85 K，data/reports/operable_of_range.json）。監督裁定 3、4（2026-12-04）：包絡加入全功率點（109% 額定 Pc、海平面、O/F 3.6，SSME FPL analog）；富燃設計溫度 1037.90 K（⚠ 模型調整，比類比高 9.75 K，只由額定包絡與全功率點決定），全功率點富氧 1030.7 K、富燃 1100.2 K；裁定 6：離設計點求解改為擬弧長延拓，60 個案例全部平衡，O/F 3.2、3.3 在高壓分支（迴路增益 > 1，高壓分支，F-4 動態穩定）；設計點對富燃溫度的折返在 1037.7536 K，+1 K 全部閉合，−1 K 低於折返、回報 PowerInfeasible。等 CI 全綠且依據補齊後才打勾。監督裁定 8：最低節流（unofficial 40%）、泵入口壓力（analog 下限）、冷卻夾套壓降 0.977（analog）補上依據，C45 不再讀佔位值；富燃設計溫度重新推導為 1159.99 K（⚠ 模型調整（超出類比不確定度），比類比高 131.84 K），全功率點富燃 1218.3 K（比 1111.1 K 高 107.2 K，只報告）；O/F 3.7–4.0 在高壓分支（F-4 動態穩定，裁定 9）；冷卻壓降偏差未量化 |
| C52 | 校正與驗證分離、構型對應稽核 | ✅ 2026-12-01 | `tests/checkpoints/C52_calibration_validation_audit.test.ts` | 每個 calibrated 值記錄 calibrated_against（Pc ← Raptor 3 海平面推力）；驗證登錄檔 data/validation.yaml（目前 C26，構型 raptor_2019）不得引用校正用過的數據、構型必須一致；飛行加上 config_id（Flight 7、11 = block2，Flight 12 = v3）。5 個反例全部被擋下：拿校正目標做驗證、構型不符、V3 模型比 Block 2 飛行、測試檔不存在、校準值沒寫來源 |
| C46 | Raptor 3 校準（使用者 12/1 選方案 3） | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，C75 補齊依據；CI 全綠於 6f7930d） | `tests/checkpoints/C46_raptor_calibration.rs` | 可辨識性（使用者選方案 3）：推力對 c* 效率敏感度 0、對 CF 效率 1.055 與 Pc 1.050 共線，單一目標只擬合 Pc。**求解器收斂**（非驗證，門檻 1e−6）：Pc 357.04 bar → 2,452.0 kN（−2.8e−11）；RVac 3（裁定 27，MA-005）面積比由官方出口直徑 2.3 m 決定（107.7，喉部為 analog），推力 2,697.0 kN 校準 RVac 3 自己的額定壓力 353.05 bar（−1.3e−11，比海平面版低 1.1%）。可辨識性：推力 ±0.5 tf 讓壓力變動 0.18%，舊的面積比擬合變動 4.2–4.4%；反例：舊面積比 81.75 的出口直徑 2.00 m 不符官方 2.3 m。只報告的敏感度見 data/reports/rvac3_sensitivity.json（改歸噴嘴效率時 RVac 3 比衝 364.6 s，採用值 368.7 s）。**沒有可用的 Raptor 3 留出數據**（測試明確檢查）；只報告的交叉比對：2019 FAA 工況流量 +2.16%（不涉及校準的 Pc）；模型 Isp 海平面 331.5 s／真空 349.6 s 對 2024 年 SpaceX 表格 350 s（未標海平面或真空、是 280 tf 目標設計）分別 −5.3%／−0.11%（2026-12-22 值） |
| C42 | 確定性 | ✅ 2026-12-01 | `tests/checkpoints/C42_determinism.rs`、`C42_determinism.test.ts` | 確定性情境（低軌 6DOF＋J2＋NRLMSISE-00 阻力＋SplitMix64 隨機力矩，20,000 步）的遙測雜湊：同種子兩次相同、換種子不同；原生 release、原生 debug、瀏覽器用的 WASM 三者都算出同一個雜湊 7f7e219a06cb9695（golden 檔 data/reference/determinism_hash.txt）|
| C59 | US1976 獨立交叉檢查 | ✅ 2026-12-01 | `tests/checkpoints/C59_us1976_crosscheck.rs` | 不共用實作程式碼，在測試裡重打報告常數，用 RK4 逐層積分靜力平衡方程。人工抄錄的 20 列 T/P/ρ 與積分結果最大差 7.0e−5（門檻 1e−4）；6 個層邊界上封閉式實作與積分差 8.9e−6；抄錯一位數（5 km 壓力 5.4048→5.4148）會被抓到 |
| C60 | 執行時步長下的守恆 | ✅ 2026-12-01 | `tests/checkpoints/C60_runtime_step_conservation.rs` | 用 vehicle.yaml 的實際步長（滑行 50 ms、動力 1 ms），400 km、傾角 51.6° 軌道一個週期：點質量能量與 \|h\| 漂移最大 5.1e−13；含 J2 時能量（含 J2 位能）與 h_z 最大 2.7e−13（門檻 1e−6）。1 ms 的捨入累積比 50 ms 大，但仍遠低於門檻 |
| C61 | 設計參數敏感度 ±20% | 待補依據（規格書 §16.9：斷言必然成立，等 C129）（原 ✅ 2026-12-04（C80 補齊依據；CI 全綠於 3952b27）） | `tests/checkpoints/C61_settling_sensitivity.rs`、`C61_sensitivity_report.test.ts` | 推進劑入口溫度（NASA CEA＋Cantera 實際流體焓）±20%：c*、Isp、推力、流量最大變化 0.10%，在目標內；甲烷 −20%（89 K）低於三相點，改用 90.68 K 並註明。Bond 沉降門檻 ±20%：沉降判定時間 ±20%，超過 ±3%，標「需來源」（vehicle.yaml 備註同步標示）。報告 docs/sensitivity-report.md。審查 8（2026-12-04）：加做注噴器壓降 15–20%（SP-125 範圍）掃描，報告 data/reports/sensitivity_injector_dp.json：在目前的佔位渦輪機械參數下，只有 15% 有功率平衡點（17.5% 與 20% 的燃料預燃室壓力超出 1,600 bar 的表格），這是 C75 預燃室化學要處理的發現 待 C129 判定：線性斜坡 a(t) 讓門檻 ±20% 必然對應時間 ±20%（外部稽核 §4.2、監督核對 #26）。 |
| C14 | 面元法：鈍頭駐點壓力 | ✅ 2026-12-01 | `tests/checkpoints/C14_newtonian_stagnation.rs` | Cp,max 公式（Rayleigh 皮托式）與獨立兩步法（正激波＋等熵）差 < 1e−12；球體面元網格（180×360）駐點面元 Cp 與 Cp,max 差 7.6e−5，積分阻力係數與修正牛頓解析值 Cp,max/2 差 3.8e−5（門檻 1%）。Mach 5、10、25，γ = 1.4 為測試輸入 |
| C15 | 稀薄流橋接 | ✅ 2026-12-01 | `tests/checkpoints/C15_rarefied_bridge.rs` | 自由分子流面元公式（Schaaf & Chambré 漫反射）積分整顆球，與自由分子流球體阻力封閉式差 7.5e−6（s = 2–20）；Kn ≤ 1e−3 與連續流（修正牛頓）逐位元相同，Kn ≥ 10 與自由分子流相同；中間 sin² 橋接在兩端值與斜率連續、隨 Kn 單調。橋接形式為 design（決策 0005）。C81（2026-12-04）：橋接改為 Wilmoth 1998 的 erf-log，極限檢查改為 P_b < 1e−6／> 1 − 1e−6 時差 ≤ 1e−6，重新通過 |
| C17 | 駐點熱流：Sutton–Graves | ✅ 2026-12-01 | `tests/checkpoints/C17_sutton_graves.rs` | 依 NASA TR R-376 式 (33) 實作，空氣 K = 0.1113（Table II，已入 vehicle.yaml 並附來源）；9 個工況與式 (33) 逐點相同（差 0）。Fay–Riddell 比較寫入 data/reports/stagnation_heating.json（NASA CEA 平衡空氣、US1976 來流、60–80 km、5–7 km/s，鼻半徑 1 m、壁溫 1000 K 為測試輸入）：Sutton–Graves 比 Fay–Riddell 低 6–9%（比值 0.908–0.936）|
| C18 | 一維傳導：半無限固體定熱流 | ✅ 2026-12-01 | `tests/checkpoints/C18_conduction.rs` | 有限體積＋Crank–Nicolson（分級網格 200 格），60 s 定熱流後在整個受熱層（溫升 > 表面 5%）與 Carslaw–Jaeger erfc 解析解最大差 8.4e−5（門檻 1%）；吸收能量與 q·t 差 1.8e−12。材料與熱流為測試輸入 |
| C19 | 貯箱熱力：封閉貯箱 | ✅ 2026-12-01 | `tests/checkpoints/C19_tank_closed.rs` | 液體＋氣枕兩節點模型（能量守恆形式），加熱 1 小時、蒸發 270 kg：質量漂移 2.5e−12、能量（含累積熱量）漂移 2.2e−12（門檻 1e−6）；不加熱時狀態完全不變。物性為測試輸入；v1 未含出流與氣液間 pV 功。C80（2026-12-04）：模型補上液體出流、增壓氣體入流與兩節點間的 pV 功（剛性貯箱，邊界功在兩節點間抵消），新增開放貯箱測試：600 s 排出 60 t、注入 525 kg 增壓氣，能量閉合誤差 4.4e−12、質量 2.7e−12，壓力符合理想氣體；無增壓排液時壓力與溫度下降 |
| C53 | 感測器目錄 | 待補依據（第一準則，規格 §16.2；由 C79 補齊；原 ✅ 2026-12-01） | `tests/checkpoints/C53_sensor_catalog.test.ts` | data/sensors.yaml 共 25 個（Super Heavy 12、Ship 13），涵蓋溫度、壓力、加速度、角速率、液位、位置、熱流、大氣數據；每個都有單位、位置、訊號來源、取樣率、量程、雜訊（皆 design）。依據：1 個有來源（Ship 迎風面隔熱層溫度，FOX 26 報導 Flight 4 拆瓦改裝熱感測器），其餘 24 個標 design 並附說明。目前 12 個有物理訊號可用，其餘待模組整合（顯示 --）。5 個反例被擋下 |
| C54 | 感測器模型 | 待補依據（第一準則，規格 §16.2；由 C79 補齊；原 ✅ 2026-12-01） | `tests/checkpoints/C54_sensor_model.rs` | 讀值 = 延遲後真值 + 高斯雜訊（SplitMix64＋Box–Muller，種子決定）→ 量化 → 飽和。關閉雜訊時誤差 < 1e−12；20 萬次蒙地卡羅：平均誤差 −8.8e−3（95% 信賴區間 ±1.1e−2）、標準差相對 −2.7e−3（區間 ±3.1e−3）；延遲、量化、飽和、取樣保持（1 kHz 模擬、100 Hz 感測器恰 100 次更新）皆正確；同種子逐位元相同、換種子不同；目錄 25 個感測器都能建立模型 |
| C16 | 係數表插值 | ✅ 2026-12-01 | `tests/checkpoints/C16_coefficient_table.rs` | 任意維度多線性插值表（Mach × α × β × 偏轉…）：60 個節點與來源值逐位元相同；沿每個軸跨越格界的變化 ≤ 3.6e−11（無跳點）；表外不外插。SU2 係數表出來前，來源值暫用 C14 面元法對測試外形的係數（測的是表，不是氣動）|
| C29 | 熱分離：剛體拆分 | ✅（含非正規／模擬數據） 2026-12-01 | `tests/checkpoints/C29_hot_staging_split.rs` | 分離瞬間各部件沿用堆疊的剛體運動（位置、速度 v+ω×r、姿態、角速度），總線動量、總角動量（含軌道項）、質量守恆到捨入誤差（實測 0）；部件慣量以平行軸定理組回堆疊慣量。助推器保留 5 顆運轉中的引擎，全部屬於 13 顆可擺動的內圈引擎，總數 33（三個數字皆讀自 vehicle.yaml，來源只有 S1 Wikipedia，依規則 7 標 unofficial）。質量、質心位置與慣量刻意用明顯的合成值（1、2、3…），因為 Block 3 的質量與慣量未公開（監督審查 1，P2-4） |
| C30 | EKF 一致性：蒙地卡羅 | ✅ 2026-12-05（C95 修正後重新打勾；CI 全綠於 4a7afb0） | `tests/checkpoints/C30_ekf_nees.rs` | 位置速度導航 EKF（重力梯度 Jacobian、Joseph 更新），400 km 低軌、加速度計雜訊 0.01 m/s²、1 Hz 位置量測 σ 10 m（測試輸入），50 次獨立模擬 600 s：5 個時刻的 ANEES 5.81–6.44，都在 χ² 95% 區間 [5.08, 7.00] 內。第一次跑時發現測試裡真值的雜訊離散方式與濾波器假設不一致（ANEES 偏低），改成與連續白雜訊精確一致的離散增量後通過，門檻未改 C95（2026-12-05）：真值改為本檔獨立寫出的二體 Kepler 解（不再用濾波器自己的 RK4 與雜訊模型），新增「錯誤雜訊模型必須失敗」測試：濾波器假設 PSD 小 100 倍時 ANEES 到 286、位置 σ 小 3 倍時 28–41，都超出區間（門檻跑之前定）。正確模型 ANEES 5.84–6.23，仍在 [5.08, 7.00] 內。 |
| C49 | 入軌導引收斂（真空段，無擾動） | ✅（含非正規／模擬數據）（含模型調整）（2026-12-22 更正地球自轉後重新打勾：起始速度是對地速度，要加上地球自轉，反例已加（PR #137）；監督複審通過，test-review-2026-12-22-c 第 8.3 節；CI 全綠於 077b167；原 ✅ 2026-12-05，9a96cf7；初始質量為乾重掃描，暫行值交 C34 A3） | `tests/checkpoints/C49_ascent_guidance.rs`, `tests/checkpoints/C49_ascent_data.test.ts` | 閉迴路線性正切導引，每 2 s 用 RK4 預測燃燒到關機並以 Newton 法重解轉向參數與剩餘時間（PEG 家族的預測–修正法，非 Shuttle PEG 逐式實作）。目標遠地點 192 km、傾角 26.5°（Flight 11，S5）、近地點 0 km（design，在來源 −6…4 km 內）。從 70 km、1.6 km/s 且帶 15 m/s 平面外速度的狀態出發，351 s 後關機：遠地點誤差 4.9 m、近地點 −4.9 m、傾角 5e−7°（設計門檻 1 km、1 km、0.05°）。推力、Isp、初始質量、初始狀態、關機高度與門檻全部移到 data/ascent.yaml 並標為 design（都不是 Ship 或 Flight 11 的數值；監督審查 1，P2-4），資料檔另有稽核測試 |
| C48 | 效能預算 | ✅ 2026-12-01 | `tests/checkpoints/C48_performance.e2e.ts` | 一個動力段物理步（42 顆 L0 引擎、US1976、氣動係數表、J2、4 個晃動單擺、6DOF RK4、10 個 0.1 ms 接觸子步）在 WASM 中取 7 次中位數：Chromium 2.89 µs、Firefox 3.02 µs、WebKit（Safari 引擎）2.86 µs，最慢 3.02 µs（預算 80 µs）；滑行段 50 ms 步長最慢可達 64 萬倍即時（需 ≥ 100×）。在本機 Mac 量測，CI 也安裝三種瀏覽器 |
| C13 | SU2 驗證：ONERA M6 機翼 | ✅ 2026-12-01 | `tests/checkpoints/C13_onera_m6.test.ts` | SU2 v8.6 官方無黏教學案例（M 0.8395、α 3.06°）與 Schmitt & Charpin 風洞數據（NASA NPARC，7 個站位）比對：各站平均 \|ΔCp\| 0.069–0.095（事先設定門檻 0.10）；最大誤差 0.3–0.6 出現在震波附近，屬無黏模型與實驗的已知差異。第一次比對時用固定 y 帶切片，掃掠角讓 x/c 偏移，平均誤差 0.15；改用網格擬合前後緣線算 x/c 後正確，門檻未改 |
| C32 | 塔臂狀態機：五種塔端故障 | 待補依據（第一準則，規格 §16.2；由 C77 補齊；原 ✅ 2026-12-01） | `tests/checkpoints/C32_tower_supervisor.rs`、`C32_tower_data.test.ts` | 監控：塔端感測資料逾時、載具廣播逾時、到達前阻尼自測、臂角是否跟上合攏曲線。10 種注入情境（合攏延遲 0.5/1/2 s、單臂卡住、阻尼失效、塔端感測失效、通訊中斷，含合攏中才發生者）全部中止並讓載具復飛，最晚在到達前 3.6 s 決定（下限 1 s），完全沒有接觸；無故障時正常捕捉、接觸速度 0.2 m/s（上限 0.5）。所有參數為 design（data/tower.yaml，稽核通過） C90／裁定 20（2026-12-05）：監督器只由健康監測訊號觸發中止；「無硬撞」改為「中止後無臂與載具接觸」；正常案例判 Captured，接觸速度 0.530 m/s 只報告，與 Flight 7 觀測下限 0.53 m/s 並列。 |
| C50 | 再入導引：無擾動與蒙地卡羅 | 待補依據（第一準則，規格 §16.2；由 C76 補齊；原 ✅ 2026-12-01） | `tests/checkpoints/C50_entry_guidance.rs` | 傾斜角預測–修正導引（每 2 s 二分 cos σ），氣動係數由 C14 面元法算 Ship 圓柱外形（52.1 m、9 m）α 60°：CL 0.405、CD 0.827。2026-12-22 依監督裁定 31、33 改寫：**全部用 Block 2 構型**，再入質量 = 乾重（下端 9,780 kg、DLR V2 類比 126 t、上端 260,195 kg）+ 頭部貯箱 31 t（類比）+ 主貯箱 0 或 70 t，共六個情境。**熱流準則目前沒有通過**：上限 358 kW/m²（類比，C76），無擾動峰值 273、455、544、660、759、863 kW/m²，依決策 0009 的 ±25% 帶為 below 1 個、within band 1 個、above 4 個；每情境 100 次蒙地卡羅的判定與無擾動相同。動壓（無擾動 4.0 到 50.9 kPa）與翻轉點誤差只報告、不判：30 kPa 與 1,000 m 都沒有來源，翻轉點可修正範圍等 C136。補上四個不靠佔位上限的檢查（門檻先寫再跑，都通過）：無擾動翻轉點誤差小於一個導引週期飛過的距離（誤差 0.0 m，允許 20.9 到 55.6 m）；傾斜角固定 0° 時誤差超過 1,000 km，必須不過；質量越大，峰值動壓與熱流越大；同一組蒙地卡羅抽樣，只用第一次角度的最大誤差 43 到 73 km，每 2 s 重算的最大 12.4 m。散布：進入角、速度、阻力為類比（G-07 #13、#14、#16，1σ 高斯），密度用 C76 隨高度變化的表（90 km 以上沒有資料，不加；所有峰值都在 67 km 以下）；升力散布沿用阻力值，無來源，設為 0 時最大動壓差不到 0.4 kPa。攻角、進入狀態、目標航程、翻轉高度仍是佔位值（進入角 −1.5° 約是 Flight 10 實測 −0.78° 的兩倍），運動方程式也不含地球自轉，所以這張表不能說明 Ship 會不會超限，也不得用來選乾重或任何輸入。全部數值在 `data/reports/c50_entry_heat.json`。原本的紀錄（單一 120 t 佔位質量）見 git 歷史 |
| C56 | 進度表稽核 | ✅ 2026-12-01 | `tests/checkpoints/C56_progress_audit.test.ts` | 62 個 checkpoint 各出現一次；每個 ✅ 的測試檔存在、編號正確、寫明 Pass 條件、確實被 CI 執行；沒有不屬於 ✅ 的測試檔；C26 不再被誤標卡住。反例檢查：把 C26 改成「卡住（等 347 s）」或刪掉一列，稽核都會失敗 |

## 其餘 checkpoint 狀態（依規格書 §15 執行順序）

狀態：✅ 通過、待補依據、進行中、只報告（都列在上表或本表）、待做、卡住（必須寫原因）、併入其他編號。由 `tests/checkpoints/C56_progress_audit.test.ts` 稽核。

| 編號 | 階段 | 狀態 | 備註 |
|---|---|---|---|
| C51 | B | 併入 C72 | |
| C12 | D | ✅ 2026-12-05（CI 全綠於 f045469） | `tests/checkpoints/C12_mesh_convergence.test.ts` | 無黏 Mach 3 圓柱前體（測試案例），N = 40/80/160 結構 O 網格（細化比 2）。SLAU2 在 N160 卡在殘差 1e−2（試過 CFL 1、凍結限制器、Venkat k 1），改用 JST 中心格式後三個網格都收斂到 1e−9（2584／4699／9109 步）；CD 1.20186 → 1.20458 → 1.20650 單調收斂，觀察階數 0.50（激波使精度降階），外插值 1.21109，細網格 GCI 0.48%，低於設定門檻 1%（門檻未改）。cfd/c12/euler.cfg 記錄格式更換的經過。審查 14 R14-3：Roache 漸近範圍比值 GCI₃₂／(r^p·GCI₂₁) = 1.0016，在 1 的 5% 內，安全係數 1.25 成立（寫入 c12_gci.json 並由測試重算；超出 5% 會自動改用 3） |
| C28 | E | 只報告（乾重不可辨識；含非正規數據） | `tests/checkpoints/C28_ascent_calibration.rs` | A1 校準（Flight 7）：33 具 Raptor 2（L1/L0 模型）、Saturn V 類比阻力（裁定 17，不確定度 57.5%）與有動力底部力、航跡角取自直播高度擬合；從 T+30 起算（之前高度讀數只有整數 km）。直播顯示 T+90 至 MECO 的 (F−D)/m 固定約 18.3 m/s²，所以第 3 段改為加速度保持（1 個參數）。8 段速度增量擬合 4 個參數，用有邊界的最小平方（有效集），從 4 個起點都到同一個最小值：節流 1.00（固定在上限）／0.91、加速度保持 18.29 m/s²、T+30 質量 5,204 t，殘差 6.3 m/s（每段 Δv 的 4.8%）。2026-12-22 更正：先前的解法碰到上限就硬截斷，停在殘差 12.0 m/s 就寫成已收斂（test-review-2026-12-22-c 第 8.2 節）。節流 1 固定在上限後，其餘 3 個參數的最大 |ρ| 為 0.919（< 0.95）；但起飛質量從 4,964 t 到 5,755 t 的最佳殘差只差 1%（6.32 到 6.38 m/s），質量實際上仍定不準；監督裁定不可辨識，維持只報告（test-review-2026-12-22-d 第 2 節）。§16.6 退路把起飛質量固定在先驗兩端：低端 4,964 t 殘差 6.4 m/s，節流 0.85／0.77、加速度保持 18.29 m/s²；高端 7,075 t 推力不足（兩段節流都在上限，殘差 40.5 m/s，31%）。兩端不一致，維持只報告。Cd ×(1±0.575) 對 4 參數擬合影響小（質量差 < 1%）。已知近似：重力用標準值，Starbase 當地低 0.17%；改用當地重力時平台 −0.07%（18.291 → 18.278 m/s²）、質量 +0.1%（test-review-2026-12-22-e），下次重算時改用 `env::earth`，最晚在 A1 用 Flight 11 驗證之前，否則 A1 不得打勾。報告 data/reports/c28_calibration.json；C87 推進劑量與 Flight 11 驗證完成前維持只報告 |
| C31 | E | 待做 | |
| C33 | E | 待做 | |
| C34 | E | 待做 | |
| C35 | E | 待做 | |
| C36 | E | 待做 | |
| C37 | F | 待做 | | 監督裁定 9／10：C75 的固定閥門轉速平衡搜尋只掃描 0.3–2.0 倍設計轉速（data/reports/branch_stability.json），0.3 倍以下未掃描，啟動暫態要自行處理低轉速區 |
| C41 | F | 進行中 | `tests/checkpoints/C41_flight_hud.test.ts`、`tests/checkpoints/C41_flight_hud.e2e.ts` | 上升段（C112、C138 第一段）接到網頁：發射台到 Ship 關機，速度、高度、引擎、推力等 12 個數值與任務時鐘只取自模擬核心的快照，沒有資料顯示 --；Ship 乾重未公開，動畫用可能範圍的上端並標明不是估計值，可切換到下端或 DLR 論文的 V2 模型 126 t（類比）；主要與全推力兩種節流情境、三種乾重的結果並列（裁定 28 第 3 節、審查 12/22-h）。瀏覽器測試把畫面與在 Node 另跑一次的核心逐字比對，並比對截圖。任務時間軸與圖表等對應的飛行段接進 Sim 後再加 |
| C55 | F | 待做 | |
| C38 | F | 待做 | |
| C63 | G | 進行中（規格 rev 347 重新定義為 M0：GLB 公尺單位與驗證器，裁定 21；原 ✅ 2026-12-05） | `tests/checkpoints/C63_toolchain.test.ts`, `tests/checkpoints/C63_glb_pipeline.test.ts` | build123d 0.14.0（tools/.venv）建範例零件（法蘭環，測試幾何）→ 無介面 Blender 5.3 套 PBR 材質後匯出 glb；兩個檔案都通過 Khronos glTF 驗證器（2.0.0-dev.3.10）0 錯誤 0 警告。Blender 不在時 tools/cad/pipeline.py 自動改用 CAD 匯出（純 CAD 路線），CI 新增 cad 工作在沒有 Blender 的 runner 上跑這條路線並驗證 裁定 21：原交付的 GLB 全部縮小 1,000 倍，測試只讀 JSON；M0 重做管線與直接讀 GLB 的驗證器。 M0（2026-12-06）：CAD 匯出改 1 unit = 1 m（Super Heavy 實測 Y 範圍 72.000 m，原檔 0.072 m）；範例件改為命名組件（sample\_part／ring／hinge\_pin，樞軸在子節點原點）；新驗證器 `tools/cad/glb_inspect.mjs` 直接解析 GLB 二進位（套用節點變換的公尺外框、三角形、draw call、UV 範圍、切線、整個網格焊接後的非流形邊、檔案大小），`check_glb.mjs` 依 `data/models/glb_checks.yaml` 檢查交付檔，塔高 149.352 m 依裁定 23 與 tower.height 146.304 m 加避雷針 3.048 m 比對（相符）；反例測試（1:1000、開放曲面、UV 超出、無切線、節點變換）都會被抓到。Blender 收尾步驟：焊接、共用材質（範例件 draw call 17 → 2）、依角度平滑、Smart UV 落在 [0, 1]、匯出切線；CI 安裝 Blender 5.3.0（SHA-256 dacb8264…）重新匯出並比對指標。相機反求工具 `tools/cad/camera_resect.py`（正規化 DLT ＋ LM，焦距未知 ≥ 6 點、EXIF 焦距 ≥ 4 點、可選一階徑向畸變）對已知位姿的合成投影自測：9 組（σ\_pick 0.5、1、2 px × 三種模式，各 40 次）重投影 RMS 最差 1.33 σ\_pick，都 ≤ 1.5（σ\_pick 定義為二維 RMS 距離）；裁定 23 的端到端自測（`tools/cad/render_selftest.py`）：Blender Workbench 從 3 個已知位姿算圖 Super Heavy GLB，標記球的紅色斑點質心加 σ\_pick 雜訊當作標點，反求後再用解出的相機算圖輪廓：σ\_pick 1、2 px 共 6 例全部通過（RMS 0.63–1.82 px ≤ 1.5 σ；輪廓 IoU 0.973–0.992 ≥ IoU\_max 0.838–0.937；Chamfer 0.30–1.20 px ≤ √2 σ），CI 用固定版本 Blender 重跑。即時幾何預算（裁定 25 §3、補充 y3，【類比】只供規劃）：參考裝置幾何 5.0 ms ÷ R 5.41 = M4 Pro 上 0.924 ms，用 M4 Pro 擬合（t0 0.0995 ms、0.1912 ms／百萬三角形、0.1477 µs／draw）反推：單一 pass 每幀 100 draw 可 4.24 M 三角形、1000 draw 3.54 M；加一次全成本陰影 pass（上限）每 pass 2.08／1.38 M（`tests/checkpoints/C63_lod_budget.test.ts`、`data/reports/c63_lod_budget.json`）。只報告：用 R_min 4.37 時 5.39／4.69 M；擬合係數各加 1σ 時 3.86／3.11 M；擬合殘差 RMS 是預算的 29 %。剩下：在參考裝置（M1 或 Iris Xe）實測後改成實測預算寫進規格；沒有參考裝置前維持類比。 |
| C64 | G | 待補依據（規格 rev 347 重新定義為 M1 外觀細節清單，裁定 21；原 ✅ 2026-12-05） | `tests/checkpoints/C64_dimensions.test.ts` | data/models/dimensions.yaml：4 份官方參考畫面（Flight 7 直播捕捉畫面、Flight 5 官方空拍、Flight 10／15 再入機上鏡頭），各附網址與時間；5 個尺寸取自 vehicle.yaml 的 sourced 值（直徑 9 m、助推器 72 m、Ship 52 m、Raptor 3 高 2.9 m）；3 個依照片估計（以助推器直徑 9 m = 44 px 為尺，tools/models/measure_still.py）：塔頂高於助推器頂 14.1 m（1σ 0.5 m）、桁架視寬 15.1 m（方塔邊長 10.7–15.1 m，方位角不明）、臂投影長 36.8 m（真實長度的下限） dimensions.yaml 的數值仍是尺寸基準；M1 另加細節清單與材質庫。 |
| C65 | G | 待補依據（裁定 21：GLB 縮小 1,000 倍、測試只讀 JSON；資產 checkpoint 重做 GLB 時一併重新打勾；原 ✅ 2026-12-05） | `tests/checkpoints/C65_super_heavy_model.test.ts` | tools/models/super_heavy.py（build123d）只讀 dimensions.yaml：箭體直徑 9 m、高 72 m（S15）、熱分離環高 3.27 m、3 片格柵翼（數量 sourced：SpaceX V3 公告 S3a「從四片減為三片，每片大 50%」；徑向 3.75 m、寬 3.58 m、厚 1.47 m，Flight 15 直播照片估計）、33 具引擎（中央 3＋中圈 10＝S15 的 13 具可擺動、外圈 20；圈半徑 0.86／2.37／3.85 m，Flight 7 引擎艙照片估計，外圈受 4.5 m 裙邊限制取 3.85 m，所以「引擎都在裙內」不是獨立檢驗；照片讀值 3.98 m 高於上限 1.2σ，記為發現：V3 裙部或鐘形口尺寸可能和 Block 2 不同；圈半徑是 Block 2 照片、V3 沿用，數量與 13＋20 分配由 S15 佐證）；Raptor 3 直徑 1.3 m、高 2.9 m（S15）。GLB 驗證 0 錯誤，CI 重建並比對 裁定 21：作廢的是 GLB，dimensions.yaml 仍有效；測試要改讀對應資產的 GLB。 |
| C66 | G | 待補依據（裁定 21：GLB 縮小 1,000 倍、測試只讀 JSON；資產 checkpoint 重做 GLB 時一併重新打勾；原 ✅ 2026-12-05） | `tests/checkpoints/C66_ship_model.test.ts` | tools/models/ship.py 只讀 dimensions.yaml：直徑 9 m、高 52 m（S15；照片核對 51.6 m，−0.8%）、鼻錐 10.1 m（以圓錐近似）；4 片襟翼（S13/S14 數量 sourced）：前襟翼根 6.9 m、展 2.1 m、梢 2.1 m（Flight 15 捕捉畫面），後襟翼根 13.0 m、展 3.8 m、梢 8.0 m（Flight 15 堆疊畫面），厚 0.85 m（後襟翼側視，梢長 7.9 m 與堆疊畫面 8.0 m 吻合）；隔熱瓦區在迎風面 180°（照片下限）。GLB 驗證 0 錯誤，CI 重建並比對 裁定 21：作廢的是 GLB，dimensions.yaml 仍有效；測試要改讀對應資產的 GLB。 |
| C67 | G | 待補依據（裁定 21：GLB 縮小 1,000 倍、測試只讀 JSON；資產 checkpoint 重做 GLB 時一併重新打勾；原 ✅ 2026-12-05） | `tests/checkpoints/C67_raptor_cad.test.ts` | tools/models/raptor.py：喉部半徑 0.1108 m 與面積比（海平面 34.34 analog、RVac 107.7，由官方出口直徑求得）直接取自引擎模型，幾何量回的面積比與輸入差 < 0.1%；海平面版出口直徑 1.30 m、總高 2.9 m，與官方 1.3 m、2.9 m（S15）一致（差 0.06%、0%）；RVac 出口直徑 2.30 m，等於官方值（裁定 27，2026-12-22）；總高 4.395 m，官方 4.4 m（高度沒有用在擬合，舊模型為 3.95 m）。鐘形長度用 NASA SP-8120 p.12 的 80% 鐘形慣例（只影響外形），壁面為拋物面近似；1/4 剖面各移除 25% 體積（供 C38）。4 個 GLB 驗證 0 錯誤，CI 重建並比對 裁定 21：作廢的是 GLB，dimensions.yaml 仍有效；測試要改讀對應資產的 GLB。 |
| C68 | G | 待補依據（裁定 21；第 2 部分併入 C123） | `tests/checkpoints/C68_tower_model.test.ts` | tools/models/tower.py：塔高 480 ft = 146.3 m 加 10 ft 避雷針（FAA 2022 PEA §2.1.4.3 p.34，sourced，原文為「約」）；邊長 14.1 m、角柱 1.3 m、斜撐 0.5 m、斜撐間距 3.38 m（43 節）取自 Flight 15 捕捉畫面（以 Ship 直徑 9 m = 56 px 為尺；若塔面不是正對鏡頭，邊長可低到 10.0 m）。全部構件熔合成單一有效實體，三角網格每條邊恰被兩個三角形共用（無破面、無非流形邊），底部在地面。黑色包覆（FAA）留給 C70 材質。GLB 驗證 0 錯誤，CI 重建並比對 裁定 21：GLB 縮小 1,000 倍；發射台與第 2 部分併入 C123。 |
| C69 | G | 併入 C124 | |
| C70 | G | 併入 C64 與各資產 | |
| C71 | G | 併入各資產 | |
| C72 | G | 待做 | |
| C39 | G | 進行中（換算係數 R 已寫定，等完整場景；只報告，見備註） | `tests/checkpoints/C39_scaling_factor.test.ts` | 監督裁定 25 修正：無參考筆電，以 M4 Pro 實測 × R 判定並標【類比】。R 在看任何場景結果前寫定（data/reference/gpu/c39_scaling.yaml，Notebookcheck 2026-12-11）：3DMark Wild Life Extreme Unlimited 與 GFXBench 5.0 Aztec Ruins High Offscreen 兩套，M1 為 3.35／3.03，Iris Xe 為 4.37／5.41，R = 5.41（Iris Xe），M4 Pro 上 p95 門檻 3.09 ms。同一裝置的基準差 M1 1.11 倍、Iris Xe 1.24 倍；監督補充裁定（y3）採逐裝置比較，兩台都可靠，由 Iris Xe 決定：R_max 5.41、R_min 4.37；M4 Pro 完整場景 p95 ≤ 3.09 ms 通過、3.09–3.82 ms 只報告、> 3.82 ms 不通過（在 16.7 ms 總額內重分配後重測） |
| C40 | G | 待做 | |
| C43 | G | 待做 | |
| C62 | G | 進行中 | `tests/checkpoints/C62_scan_scope.test.ts`（D-60、D-84 已合併） | 派工進度見檔頭總覽 |
| C44 | G | 進行中 | `tests/checkpoints/C44_release.test.ts` | 第 1 部分（第三方資料授權清單，D-77）完成；第 2 部分（只存事實掃描，Duet D-107）與第 3 部分（授權條款，Gemini G-21）已派工；待做：公開網址上線、頁面標明「非官方、依公開資料」、其餘 checkpoint 全綠 |
| C73 | 第一準則規則 5 | ✅ 2026-12-01 | `tests/checkpoints/C73_first_principle.test.ts` | 五個資料檔每個數值都有 kind；物理量標 design 的 0 個（無依據者改 unverified，舊數字只留在 placeholder，模擬器程式不得讀取，只有「待補依據」checkpoint 的測試可讀）；新增 derived（公式＋輸入）與 analog（參考系統、頁碼、相似性理由）狀態；vehicle.yaml 只有二手來源的數值 32 個，清單在 data/reports/secondary_only.json（C62 引用）。CF 效率依審查 3 R3-1 由 FAA 349.6 s（真空）推導為 0.9644，Raptor 3 標 analog；重新校準 Pc 356.95 bar（原 344.19）、RVac 擴張比 81.57。審查 4：Raptor 3 借用的 2019 喉部、擴張比、c* 效率改成 analog 參數；推進劑入口溫度改成 unverified 參數；校準值若（沿依賴鏈）用到 unverified 輸入，必須列出 pending_checkpoints 且都是待補依據；core/src 每個浮點常數都列在 data/code_constants.yaml（數學、單位、數值、來源或待補，待補 11 個屬 C76、C77、C81）；numerical 設定都附 evidence；表格定義域改 numerical；flip_miss 改 physical |
| C74 | CI 重新產生離線結果 | ✅ 2026-12-04（CI 三個工作全部通過：86e0bd7、e8ff296、f3a3b1e） | `tests/checkpoints/C74_offline_regeneration.test.ts` | 新 CI 工作 offline：安裝 tools/requirements.txt 後執行 tools/regenerate_offline.py，重跑 NASA CEA／Cantera 燃燒表與 Raptor 表、CoolProp 過冷研究、Sutton–Graves 與 Fay–Riddell 比較、NRLMSISE-00 BLOCK DATA（從 NASA SPDF 下載並核對 SHA-256）、C13 ONERA M6 比較（SU2 表面解壓縮後提交在 cfd/results/c13_surface_flow.csv.gz），與已提交檔案比對（數值相對 1e−9、絕對下限 1e−12；產生的 Rust 表數字以外的文字逐字相同，數字同樣容差，因 Linux 與 macOS 的 CEA／Cantera 末位數不同），本機 11 個輸出全部一致。所有輸出、輸入與產生器的 SHA-256 記在 data/reports/offline_manifest.json，一般 CI（無 Python）也會核對，手改產生的檔案就失敗。CEA v3 的 Python 介面不產生 .out 檔，原始 CEA 數值已逐格存在 JSON 的 cea 欄位 |
| C75 | Raptor L1 物理化 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，CI 全綠於 fe3d48b；富燃溫度：平衡，Astrium 實測支持、實測比平衡低 7–24%；不完全反應時無可閉合設計點，只報告；冷卻壓降偏差未量化） | `tests/checkpoints/C75_injector_dp.rs`, `tests/checkpoints/C75_turbomachinery_sensitivity.rs`, `tests/checkpoints/C75_cooling_jacket_sensitivity.rs`, `tests/checkpoints/C75_branch_stability.rs` | 已完成：CF 效率由 FAA 349.6 s 推導（0.9644，Raptor 3 analog）；喉部、擴張比、c* 效率改 analog；注噴器壓降改 NASA SP-125 經驗值 15%（analog）；15–20% 掃描在目前佔位渦輪機械下只有 15% 有功率平衡點（報告 data/reports/sensitivity_injector_dp.json）。SP-8107 的 SSME 泵與渦輪效率已記錄，有來源的效率優先，預燃室狀態將由它重推。MA-002：泵與渦輪效率已改為 SP-8107 類比值；預燃室混合比改為逐工況求解（固定幾何渦輪），設計渦輪入口溫度富氧 932 K（analog）、富燃 1040 K（模擬，比 SSME 類比 1028 K 高 11.85 K，決策 0008）。審查 9：注噴器 Δp 掃描以新模型重跑（15% 最低可閉合富燃溫度 1037.76 K；17.5%、20% 在 1200 K 內無設計點）；效率敏感度：同類範圍內最低可閉合溫度 1003.8–1088.1 K，調整量 11.85 K 在類比不確定度內 |
| C76 | 第一準則 | 進行中（第 1 部分進入介面狀態、第 2 部分加熱模型與熱流上限、第 3 部分太空天氣、第 4 部分旋轉地球、第 5 部分密度散布） | `tests/checkpoints/C76_entry_interface.test.ts`, `tests/checkpoints/C76_swept_cylinder_heating.rs`, `tests/checkpoints/C76_space_weather.test.ts`, `tests/checkpoints/C76_rotating_earth.rs`, `tests/checkpoints/C76_density_dispersion.rs`, `tests/checkpoints/C76_space_weather_flights.test.ts` | 進入介面（400,000 ft = 121.92 km，太空梭定義，Joosten 1985 p.114，analog）狀態從官方直播每秒讀出的速度、高度與時鐘擬合（tools/webcast_overlay.py、tools/entry_interface.py，讀數存 data/reference/webcast/）：Flight 10 T+41:32.8、7415.5 m/s、γ −0.780°；Flight 11 T+41:17.5、7417.0 m/s、−0.775°；Flight 13 T+41:49.1、7413.6 m/s、−0.903°；Flight 15 T+22:01:40.3、7453.5 m/s、−0.707°（1σ：時間 2.5–3.1 s、γ 0.002–0.003°）。畫面速度由 Flight 15 軌道讀數證明是對地速度。測試由存下的讀數重算全部數值。C50 的資料測試原本要求 entry.yaml 全為 design，依第一準則改為「沒有 physical 值是 design」。第 2 部分：後掠圓柱駐點線加熱採 Tauber NASA TP-2914 式 (41)（常數 1.29e−4、0.18，sourced），實作與手寫公式差 5e−16；Λ=0 換算成球（×√2）與 Fay–Riddell（NASA CEA）比值 0.964–1.002，在決策紀錄 0009 的 ±25% 帶內（門檻先定再跑；±25% 是 TP-2914 Fig. 3 激波管數據散布）。熱流上限由 q = εσT⁴ 與 TPSX RCG 塗層（ε 0.873±0.044、多次使用溫度上限 1640±82 K，analog）推得 358 kW/m²（1σ 74 kW/m²），存為 limits.heat_flux_tps；C50 的機制回歸仍用原本 unverified 的 limits.heat_flux，因為 C50 的攻角、質量、鼻半徑仍未查證，用那些輸入的峰值 474 kW/m² 會超過 358（只報告）。第 3 部分：各次再入日（UTC，由維基百科發射時間〔unofficial〕加進入介面任務時間）的 NRLMSISE-00 輸入取自 CelesTrak SW-All：F10 f107 202.3／f107a 155.4／Ap 6；F11 141.4／144.3／7；F13 147.6／129.4／7；F15 119.3／111.3／3（f107 取前一日觀測值、f107a 取以再入日為中心的 81 日平均，依官方 Fortran 註解）；F10、F11 再入在 UTC 午夜後 11.5 分與 4.3 分，發射時間誤差超過這個量就要換日（已註明）。第 4 部分：旋轉地球 3 自由度再入（core/src/gnc/entry3d.rs，地固座標系的牛頓第二定律加科氏與離心項，重力含 J2）：無氣動、無 J2 時旋轉座標能量積分 3000 s 漂移 2.8e−15；與慣性系積分再轉回地固系比對 2000 s 差 8e−8 m；Ω=0、J2=0 時與 C50 平面模型差 1e−8 m；投影出的 V、γ、ψ 變化率與 Lu & Rao（AIAA 2004-0702）式 4–6 差 1.3e−10，但該文式 (5) 離心項 sinγ cosψ sinφ 前印的是負號，推導應為正號（用印出的負號差 1.6e−3，已記錄）。第 5 部分：密度散布改用 TM-2008-215633 表 3-14 的 KSC ±3σ 極值（Earth-GRAM 的 Range Reference Atmosphere 氣候資料，本專案無法取得 Earth-GRAM 程式；抄錄存 data/reference/tm2008_ksc_density_extremes.yaml，analog），σ(h) = max(|max|,|min|)/3，0–90 km 為 1.07–8.47%，90 km 以上沒有資料（不外插）；12.8 km 得 2.81%，與 R13-1 動壓預算用的 2.8% 一致。（2026-12-22 更正，D-82：改用同一文件表 3-15 直接給的 σ(ρ)/ρ，0–90 km 為 0.74–8.12%，8.612 km 內插得 1.071%；上述表 3-14 換算值已不用。）其餘（真值與飛行電腦大氣分開、C50 改用各次飛行的進入狀態、太空天氣、旋轉地球與新散布）待做；見 docs/findings/C76_entry_interface.md。待辦（審查 14 R14-2）：真值大氣／風與飛行電腦大氣尚未分開，所以動壓誤差預算中的風與密度兩項在模擬中實際為零；由 C76 第 6 部分負責（真值大氣加 RRA 密度散布與風剖面、飛行電腦用名目模型），完成前 C50 蒙地卡羅的動壓結果只報告、不判定 |
| C77 | 第一準則 | 進行中（第 1 部分：Flight 7 捕捉速度） | `tests/checkpoints/C77_catch_speed.test.ts` | 看過 Flight 5 官方空拍與 Flight 7 直播的捕捉畫面：都是側面視角、攝影機移動，臂的張角、角速度、延遲量不出來，維持 unverified（docs/findings/C77_tower_catch.md）。量得出來的是助推器速度：Flight 7 直播 SPEED 疊字以 30 fps 讀取（讀到 90% 以上，讀數存 data/reference/webcast/f7_catch_speed_overlay.json）：T+399–409 平均減速度 4.132 m/s²、T+411–413.3 為 1.223 m/s²、T+415.0 速度歸零、歸零前 1.5 s 平均 0.53 m/s（只報告，供 C33 比對）。C32 的資料測試原本要求 tower.yaml 沒有 sourced 值，依第一準則改為「沒有 design 值」。臂面摩擦係數：介面是否潤滑、兩邊鋼材硬度都未公開，而鋼對鋼摩擦範圍很大（NASA TN D-5916：空氣中 0.5–0.97），無法選單一值，維持 unverified，另存空氣中乾摩擦上下限 0.5、0.97（analog）供敏感度分析。其他航次（Flight 5 的時間軸、Flight 8 驗證）待做 |
| C78 | 第一準則 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-22 更正地球自轉後重新打勾：ascent.yaml 寫明讀數是對地速度並附證據（PR #137）；監督複審通過，test-review-2026-12-22-c 第 8.3 節；CI 全綠於 077b167；原 ✅ 2026-12-05，2874ae6 與 91f0710） | `tests/checkpoints/C78_ascent_inputs.test.ts` | 進度（2026-12-05）：data/ascent.yaml 的推力 14.76 MN 與 Isp 360.3 s 改由 L1 Raptor 2 模型 × Ship V2 引擎數（3+3）推算（simulated）；初始狀態取 Flight 11 官方直播分離前 T+156 的讀數：高度 58.0 km、速度 4586 km/h、航跡角 35.1°（由高度變化率推導）；平面誤差 15 m/s 改為 numerical design（測試擾動）。C49 以新輸入重新通過（遠地點誤差小於 0.1 m，2026-12-22 重跑）。V3 構型（Ship V3：3 Raptor 3 + 3 RVac 3，推力 15.85 MN，比官方 Ship 總推力 15,828.1 kN 高 0.14%；Isp 359.1 s，simulated，2026-12-22 依裁定 27 更新）也跑一次導引收斂並通過（遠地點誤差小於 0.1 m，2026-12-22 重跑）。關機高度 150 km（Flight 11 直播 SECO）、近地點目標 −1 km（S5 範圍中點）、分離點緯度 26.048°（發射台座標為 FAA OE/AAA，有來源（C96）；傾角 26.4° 為 unofficial、航程 70 km 沒有讀數，所以仍是 simulated）。初始質量依裁定 13 改為乾重掃描（6 具引擎乾重到 400 t，6 點，含 85 t、340 t）：V2、V3 在 9–250 t 都收斂並到達目標；340 t 以上推進劑不足，到不了目標（照實報告）；二分法得能到達目標的最大乾重 V2 260.2 t、V3 276.3 t（只報告，data/reports/c49_dry_mass_range.json；裁定 27 後 V3 Isp 359.1 s，若 1.1% 改歸噴嘴效率則 357.1 s、273.2 t）。2026-12-22 更正地球自轉：先前的 225.0、238.8、236.0 t 把直播的對地速度當成慣性速度。導引初始猜值改由物理推導（審查 12 R12-1）。Flight 10 的 1/a 擬合（docs/findings/C34_f10_ship_mass_fit.md）：全加速度得 Isp 364 s，與模型 360 s 一致；質量不採用，交 C34 |
| C79 | 第一準則 | 進行中（感測器逐一補依據，尚未全部完成） | `tests/checkpoints/C79_dynamic_pressure_budget.test.ts` | 進度：4 個 IMU 感測器改用 LN-200 光纖陀螺 IMU 的公開規格（NovAtel IMU-LN200 規格頁，標 analog「同級真實硬體」）：取樣 200 Hz、陀螺量程 ±1420 °/s、角隨機游走 0.07 °/√h（換算每筆雜訊 0.0165 °/s）、加速度計量程 ±40 g；加速度計白雜訊規格書未列，維持 unverified 並記錄搜尋。其餘 21 個感測器待查。2026-12-05：氣枕與燃燒室壓力感測器改用 Taber 2911 規格（量程 0–100 psia／0–10,000 psia，靜態誤差帶 ±0.25% FSO 當 1σ）；駐點熱流改用 Medtherm 64 系列 Gardon 計（500 Btu/(ft²·s) 量程、重複性 ±0.5%）；導航高度與速度改用 NovAtel OEM729（100 Hz、1.2 m、0.03 m/s；量程因出口管制版本不同維持 unverified）。溫度感測器改用 ASTM E230-87 熱電偶容差（NIST Monograph 175 引用，審查 12 R12-2）：預燃室與蒙皮用 K 型（−200–1250 °C，±2.2 °C 或 ±0.75%，0 °C 以下 ±2%），迎風面隔熱瓦用 B 型（870–1700 °C，±0.5%），σ = a/√3。液位改用 American Magnetics Model 175（±0.1% span，σ = a/√3）。剩舵面角度（TE R30A RVDT 只到 ±60°，襟翼 −10–100° 超出）、各感測器取樣率；動壓雜訊由導航速度雜訊傳遞（σ_q = ρvσ_v ≈ 4 Pa，simulated），取樣率同導航 100 Hz。審查 13 R13-1：動壓誤差改為 σ_q² = (ρvσ_v)² + (ρvσ_w)² + (q·σ_ρ/ρ)²，在示意的最大動壓狀態（ρ 0.3 kg/m³、v 450 m/s、q 30,375 Pa，simulated）三項分別為：導航速度雜訊 4 Pa；風 203 Pa（σ_w 1.5 m/s，KSC 風剖面儀與氣球的精度，NTRS 20190000737 p.2 表 1，Schumann 等 1999 p.539 表 2 實測 1.39–1.89 m/s，analog）；密度 851 Pa（σ_ρ/ρ 2.8%，TM-2008-215633 p.3-15 表 3-14 的 KSC ±3σ 密度極值內插到 12.8 km，analog）；合計 875 Pa（q 的 2.9%）。目前模擬器沒有風模型，真值與飛行電腦用同一個大氣，所以這兩項在模擬中仍是零，分開真值與飛行電腦模型列為待辦（C76）。審查 13 R13-2：格柵翼與襟翼角度改用全圈解析器 GD-OTS RP007-010BBFA-M0V（單速、360°、最大誤差 10′，手冊 p.29，依 MIL-R-23417 製造，analog「同級真實硬體」）：量程 ±180°，σ = 10′/√3 = 0.0962°（不含 R/D 轉換器誤差）。審查 13 R13-3：取樣率改用 NASA Ares I-X 發展飛行儀器（DFI）量測清單（Huebner 等 IAC-09-D2.6.5 p.3 表 1，analog）：氣枕壓力屬靜壓 50 Hz（Goushcha p.7：實飛 Ares I-X 外部靜壓約 10 Hz、Artemis I 低於 100 Hz）；燃燒室壓力屬非穩態壓力 1200 Hz（實飛約 650 Hz）；溫度與熱流屬熱量測 50 Hz，共 11 個。液位與舵面角度的取樣率在 DFI 清單沒有對應類別，依規則 7 標 simulated：液位 10 Hz（AMI 175 反應時間 300 ms，每個反應時間取 3 筆），舵面角度 50 Hz（每個 GNC 週期讀一次）。IMU 加速度計白雜訊：LN-200 未公開速度隨機游走，改用同級 NovAtel IMU-ISA-100C（FOG 陀螺加 MEMS 加速度計）的 0.018 m/s/√hr，換算 200 Hz 每筆 σ = 4.24e−3 m/s²（analog）。2026-12-22（D-82）：動壓預算的密度項改用表 3-15，在 8.612 km 為 1.071%，合計 359 Pa（q 的 1.5%），取代上面表 3-14 換算的數值 |
| C80 | 流體與熱：Bond 0.84、沉降、貯箱第一定律、NIST 物性 | 進行中（原 待補依據（規格書 §16.9：死碼斷言（C95，已完成）與單行公式自驗，等 C129）（原 ✅ 2026-12-05（管流層流轉捩用 NASA SP-125 p.283 的 Re 1200，analog；CI 全綠於 a9beaac））） | `tests/checkpoints/C80_reorientation.rs` | 已完成：沉降門檻改 NASA TN D-2267 臨界 Bond 數 0.84（以半徑計，analog）；沉降時間依 NASA TN D-3789（Lewis 落塔）式 (1)(2)：V0 = 0.48(aR)^½[1 − (0.84/Bo)^(Bo/4.7)]、a_L = 3.8V0²/R，與獨立計算差 < 1e−12；9 m LOX 貯箱在 1e−5 到 1e−2 m/s² 全落在噴泉區（We 14 到 1.4e4 ≥ 4），論文對噴泉區沒有收集速率關係，所以模型回報「無」而不自訂時間；C19 補出流、增壓與 pV 功並閉合到 5e−12；LOX／CH₄ 物性改用 NIST 參考狀態方程（CoolProp，data/fluid_properties.yaml）；遲滯帶改為數值設定（判定去抖動，不是流體性質）；C18 是對解析解的數學驗證（規格 §16.1 H 允許保留測試輸入），密度改用 LI-900 名義值 144 kg/m³（NASA 20110002877），飛行用的隔熱瓦物性在 C76 C95 第一部分（2026-12-05）：原本 4 個加速度都在噴泉區，「沉降時間隨加速度遞減」的斷言從未執行（監督核對 #23）；新增 4 個非噴泉區點（a 1.0–2.5e−6 m/s²，Bo 1.75–4.38、We 0.08–2.11），沉降時間 13,030 → 2,513 s 遞減，並斷言至少檢查 3 點。公式自驗已由 D-14 改與 NASA Lewis 實測數據比對（已合併）；是否重新打勾待 C129 完成後由監督判定。 |
| C81 | 稀薄過渡區橋接（Wilmoth 1998） | ✅ 2026-12-04 | `tests/checkpoints/C81_wilmoth_bridge.rs` | 橋接改為 Wilmoth、Blanchard、Moss（1998，NTRS 20040095951）式 (4) 的 erf-log 關係 P_b = ½(1 + erf{√π/ΔKn · ln(Kn/Knm)})，係數混合依式 (1)。常數照原文表 2 逐字：ΔKn = 6.2146（= ln 500，論文的鈍體通用值）、Knm = 0.1805（Viking 70° 球錐的軸向力），標 analog（Starship 不是球錐，Knm 在論文各載具間 0.0475–0.4894）。與獨立的 erf 級數比對差 3.9e−16，P_b(Knm) = ½。C15 依新模型重新通過：Kn ≤ 8.5e−7 與連續流差 ≤ 1e−6、Kn ≥ 3.9e4 與自由分子流差 ≤ 1e−6，過渡區單調 |
| C82 | 數值設定佐證 | 進行中（第 1、2 部分通過：L0 節點數、步長收斂；第 2 部分 CI 全綠於 feafe97；含模型調整 MA-001、MA-005。第 3 部分回歸門檻、第 4 部分 GNC 50 Hz 對照已完成本機測試；控制增益裕度待 C31 控制器） | `tests/checkpoints/C82_step_convergence.rs`, `tests/checkpoints/C82_regression_gates.test.ts`, `tests/checkpoints/C82_gnc_rate.rs`, `tests/checkpoints/C82_numerical_convergence.rs`, `tests/checkpoints/C82_model_adjustments.test.ts`, `tests/checkpoints/C82_model_adjustments.e2e.ts` | 第 1 部分 L0 節點數收斂：第一次依原判準未通過（誤差卡在 3.5e−6，紀錄 docs/findings/C82_l0_node_convergence.rs.txt）；依規則 9 調整模型（MA-001，決策 0007：L1 燃燒表由雙線性改為單調三次內插，表值不變）後，以原判準重跑通過：7／13／25／49 節點誤差 3.2e−5／8.8e−6／2.5e−6／6.4e−7，觀測階數 1.85、1.83、1.96。調整清單 data/reports/model_adjustments.json，首頁顯示「⚠ 模型調整」。其餘部分（1 ms／50 ms 步長 Richardson、GNC 50 Hz、回歸門檻）待做。第 2 部分（裁定 14）：RK4 步長收斂，捨入下限由測試量測，只在誤差高於下限 100 倍的步長組檢查階數：開迴路 Ship V3 燃燒 3.91–4.00（4 組）、軌道滑行 4.19–4.06（3 組）；閉迴路 1 ms 與 0.5 ms 差 2.2e−5 m（RVac 3 比衝更新後重算，MA-005）。第 3 部分（審查 1 P3-2）：規格門檻遠大於實測值的地方，旁邊加回歸門檻（實測值 10 倍、進位到一位有效數字，只在比規格門檻緊時才加），登記在 data/regression_gates.yaml，測試以 tests/support/gates.rs、gates.ts 檢查；C82_regression_gates 檢查每個門檻比規格緊、為實測值 5–20 倍、且在對應測試裡恰好被呼叫一次。目前 36 個（C04–C29、C57、C60、C76、C81 等）；比規格寬的不加（例如 C06 3.9e−3 對 1e−2、C12 GCI 0.48% 對 1%）。第 4 部分：9 m 貯箱一階晃動即使在 IMU 滿量程 40 g 也只有 2.02 Hz，是 50 Hz 的 Nyquist 25 Hz 的 0.081；50 Hz 與 Ares I 導航送飛控的頻率相同（NTRS 20080048254 p.2），25 Hz 正是 Ares I-X 飛控可解析的上限（NTRS 20080040163 p.8，含前 4 對彎曲模態）。模擬器是剛體，彎曲不是受控模態（已寫在 evidence） |
| C83 | 構型參數集（頁面只有 V3） | ✅（含非正規／模擬數據）（2026-12-04，CI 全綠於 c70e054 起） | `tests/checkpoints/C83_config_core.rs`, `tests/checkpoints/C83_config_sets.test.ts`, `tests/checkpoints/C83_config_selector.e2e.ts` | Nicholas 12/4：最終頁面只有 V3。vehicle.yaml 的 configs 保留 block2 與 v3 兩組（14 個角色），預設改為 v3；block2 只供內部校準測試。模擬核心預設 V3（快照構型碼 1），仍可載入 block2。網頁拿掉構型選擇器，固定顯示 V3 的載具表與 Raptor 3 引擎台，常駐「推估：由 V2 數據推算」橫幅與數量；E2E 確認畫面沒有 V2 選項。多數載具尺寸仍是維基百科來源（unofficial） |
| C84 | Raptor 2 L1 模型 | ✅（含非正規／模擬數據）（含模型調整）（2026-12-05，C75 補齊依據；CI 全綠於 6f7930d） | `tests/checkpoints/C84_raptor2_l1.rs` | Raptor 2 沿用 Raptor 3 的 L1 方程與求解器；喉部、擴張比、c* 效率、CF 效率皆為 2019 FAA 引擎的 analog（附參考系統、頁碼、相似性理由）。以有來源的 230 tf 校準：Pc 329.78 bar（求解殘差 2.9e−13）；RVac 2 以 258 tf 擬合擴張比 117.98（殘差 1.0e−14），決定方式與 RVac 3 不同：RVac 2 沿用 Raptor 2 海平面版的燃燒室壓力，擬合面積比；RVac 3 的面積比（107.7）由官方出口直徑求得，改擬合壓力（裁定 27），所以兩個面積比不能直接比較。RVac 2 的值未公開、僅為模型推導。由 L1 產生的 L0 表（25 節點、40–100%）在 100% 海平面推力 2,256.0 kN。C47 已登錄兩個 Raptor 2 校準器。SpaceX 未公開 Flight 7–11 實際飛行的 Raptor 2 推力等級（S5a、S6a 未提推力），以 S3a 的 230 tf 為目標 |
| C85 | V3 推估參數 | ✅（含非正規／模擬數據） 2026-12-04 | `tests/checkpoints/C85_v3_estimates.test.ts` | V3 缺來源的值依規則 7 由 V2 推估、標 simulated：Block 3 助推器乾重 274,651 kg（V2 結構依長度 72/71 縮放、換成 Raptor 3 引擎；輸入的 V2 乾重 275 t 是 unofficial；不確定度無法推導，標「未量化」），附 method、derived_from、search_log、替換對象。V3 Ship 乾重因 V2 值本身未知，無法推估，維持 unverified 並記錄 search_log（由 C34／C28 負責）。官方 V3 值（S3a 推力與乾重、S15 高度與推進劑量）全部維持 sourced，沒有被推估值取代；V3 飛行在 §16.6 分配表中只出現在 A6 留出驗證。替換報告 data/reports/v3_replacements.json 列出每個推估值、替換對象與受影響的 checkpoint；稽核器要求 simulated 值一定附不確定度與替換對象 |
| C86 | 第一準則規則 7 | ✅ 2026-12-04 | `tests/checkpoints/C86_flagged_values.test.ts`, `tests/checkpoints/C86_flagged_values.e2e.ts` | 新狀態 unofficial（來源網址、取得日期、search_log）與 simulated（method、derived_from、search_log），缺欄位即擋下；標記沿 derived_from、depends_on、analog_of 傳遞。只有二手來源（Wikipedia、媒體）的 31 個值改為 unofficial，刪除與 3+3 配置矛盾的 ship.max_thrust_block3。報告 data/reports/flagged_values.json 列出全部標註值，首頁常駐「使用中的非正規／模擬數據」清單（E2E 比對兩者一致）。C52：simulated 不得當驗證參考、unofficial 只能做只報告的比對、derived 值的輸入不得再當驗證（審查 S2-1）。讀到 unofficial 值的 ✅ checkpoint 標「✅（含非正規／模擬數據）」（目前 C29） |
| C87 | V2 參數補齊（規格書 §16.7，程式審查 6 R6-1；排在 C28 之前） | ✅（含非正規／模擬數據） 2026-12-04 | `tests/checkpoints/C87_v2_parameters.test.ts` | V2 參數集 14 個角色都有依據或有人負責。Block 2 Ship RVac 數改為推導值 3：S5a（Flight 11 官方頁）寫「six Raptor engines」，時間軸「LANDING BURN 3 TO 2 ENGINES」證明 3 顆海平面引擎，6 − 3 = 3（一手文字優先於直播量測）。Block 2 助推器推進劑量與 Ship 乾重查過 SpaceX 載具頁與飛行頁、FAA 2025 EA（2022 PEA 與升級包絡，非 Block 2 專屬）、LC-39A EIS、NTRS、AIAA 都沒有，維基百科的矛盾值（3,400／3,650 t）與「需更好來源」的 85 t 不採用，數值清為空，各有逐值 search_log，分別由 C28（A1 校準）與 C34（A3 校準）負責。V2 尺寸多數仍只有維基百科來源（unofficial） |
| C88 | 導引與導航數學錯誤（規格書 §16.9，外部稽核 #2、#5） | ✅ 2026-12-06（CI 全綠於 d5b5d09） | `tests/checkpoints/C88_guidance_navigation_math.rs`（另 C30 測試改用 PSD） | (1) 入軌導引的 residual 航跡角改為減去徑向與平面外分量後的真角度（e109207），新增任意 γ 的關機條件 `Cutoff`：閉迴路導引到 γ = +5° 與 −3°，半徑、速度、γ 誤差 < 1e−3 m、1e−4 m/s、6e−14 rad，遠／近地點與由 (r, v, γ) 解析算出的值差 < 1 mm（門檻 1 m、0.01 m/s、1e−6 rad、1 m，跑之前定）。(2) EKF 過程雜訊改為 PSD（m²/s³），連續白雜訊 Q = q[dt³/3, dt²/2; dt²/2, dt]；從 P = 0 推 10 s，速度變異 / qT 與位置變異 / (qT³/3) 偏差 ≤ 3e−11，步長 1 s 與 0.01 s 結果相同（門檻 1e−6）。C30 改用 PSD 後 ANEES 5.84–6.23，仍在 [5.08, 7.00] 內。(3) 創新協方差奇異時 `update_position` 回傳 false、狀態與協方差不變，不再 panic。測試的載具與狀態都是測試輸入，不是 Starship 數值 |
| C89 | Raptor 推力室：推力係數與背壓用同一面積比（規格書 §16.9，外部稽核 #3、覆檢 #16） | ✅（含非正規／模擬數據）（含模型調整）（2026-12-06，CI 全綠於 b094690；讀取 throttle\_min（unofficial）與富燃預燃室設計溫度（simulated）） | `tests/checkpoints/C89_thrust_chamber_area_ratio.rs` | NASA CEA 真空推力係數表改成三維（O/F 3.0–4.2 × Pc 100–500 bar × ε 34.34–200，與主燃燒室表同一 CEA 問題，`tools/rvac_cf_table.py`，C74 重產）；ε = 34.34 切面與 MAIN\_CF\_VAC 完全相同（差 0）。L1 推力室改在引擎自己的面積比取 CF，F\_vac − F(p\_amb) = p\_amb ε A\_t 到 1e−15（ε 34.34、60、100）；暫行的「只接受 34.34」錯誤移除。表涵蓋 §16.6：O/F 3.2–4.0、Pc 132–389 bar（Raptor 2 的 40% 到 Raptor 3 的 109%）、海平面與 RVac 2、3 的面積比。NaN、無限大與表外輸入（ε 300、O/F 5、Pc 600 bar）回傳錯誤。RVac 的校準輔助函式改走同一張表與同一插值（L1），L1 的 RVac 引擎真空推力與之完全相同，並能建 L0 表。插值從雙線性改為單調三次後，校準值小幅變動：RVac 3 面積比 81.567 → 81.552（−0.02%）、RVac 2 117.969 → 117.932（−0.03%），校準報告與 Raptor 模型已重產 審查 18 R18-1：`tools/cf_interp_check.py`（C74 重產）在節點之間直接跑 CEA（RVac 2、3 校準面積比與每對 ε 節點的幾何中點 × O/F 3.2、3.6、4.0 × Pc 150、337.5、362.5 bar，共 108 點），表內插值最差偏差 4.9e−5（門檻 0.1%，事先定），不需加密節點。 |
| C94 | 稽核器漏洞（規格書 §16.9，外部稽核 §2.3，監督核對 #15–#18） | ✅ 2026-12-06（CI 全綠於 d5b5d09） | `tests/checkpoints/C94_auditor_gaps.test.ts` | 每個漏洞一個反例測試，都先在舊稽核器上確認失敗（9 項中 6 項紅，另 3 項檢查新產生的報告內容）：(1) `lookup` 看得懂 `sensors[13].noise_sigma`；(2) simulated 的 derived\_from 不存在時報錯；(3) 依賴鏈跨檔追蹤，sourced 的 depends\_on 也追：entry.yaml 的 12 個太空天氣值因依賴維基百科發射時刻而被標記（via 有內容）；(4) simulated 值記錄它依賴的標記值；(5) primary\_cited\_not\_yet\_read 當成二手來源。C73 的二手清單改掃全部 6 個資料檔：從 0 筆變 14 筆（Flight 7 的 9 個事件時間，S6a 沒有時間軸所以改只掛 S6，等 C96 由直播重新量測；ascent.yaml 的 perigee\_min／max；Flight 11 軌道 2 筆；sensors 的 FOX 26 依據）；標記清單 54 筆，15 筆有 via。sensors\[24\] 的示意最大動壓狀態（ρ 0.3、v 450，假的 derived\_from）改用 Flight 7 官方直播疊字實測：T+63 s、高度 8,612 m（疊字整數 km，四捨五入與截斷兩種讀法取中點，±174 m）、速度 316.5 m/s、US1976 密度 0.4885 kg/m³、q 24.5 kPa（`tools/f7_max_q.py`，`data/reports/f7_max_q.json`）；q 誤差預算重算為 459 Pa（密度 396、風 232、導航 4.6）。13 筆過期的「Sample rate stays unverified」註解改正。code\_constants 的 Re 1200、Bo 0.84、TN D-3789 小貯箱係數改標 analog；supervisor.rs 的 1° 閉合門檻登記為待補（C90） |
| C95 | 無效測試的 P0 部分（規格書 §16.9 的 C95a：C30、C50、C80、C82；審查 18 R18-2） | ✅ 2026-12-06（CI 全綠於 b094690） | `tests/checkpoints/C95_tests_catch_bad_implementations.rs` | 修正已在各自的測試裡完成（C30 獨立 Kepler 真值與錯誤雜訊反例、C50 對稱 ±25% 帶、C80 非噴泉區單調性、C82 不讀未查證值的替代數字）。本測試把刻意弄壞的實作餵給同一套檢查，每項都必須被抓到：C30 濾波器雜訊假設小或大 100 倍、位置 σ 小或大 3 倍時 ANEES 離開 χ² 區間（正確濾波器留在區間內）；C50 舊的單側帶把 1.2 倍上限的峰值判成「超限」，對稱帶判「帶內」（2026-12-22 依裁定 33 改用固定合成值 1.2 倍與 1.4 倍，不再依賴 C50 的結果；另核對 C50 報告裡每個判定都等於重算值）；C80 沉降時間隨加速度變長、缺值或少於 3 點都失敗；C82 讀到 unverified 值即報錯。C50、C80、C82 的測試改呼叫共用檢查 `tests/support/c95_checks.rs`，所以本測試驗的就是它們實際用的檢查 |
| C96 | 發射場與時間（規格書 §16.9） | ✅（含非正規／模擬數據）（2026-12-07，CI 全綠於 c95d5ba） | `tests/checkpoints/C96_flight7_event_times.test.ts` | 第 1 部分（P0，A1 校準航次最急）：Flight 7 事件時間原本掛 [S6, S6a] 標 sourced，但 S6a 沒有時間軸，實際只靠維基百科。改由官方直播逐格量測（`tools/f7_engine_events.py`，`data/reports/f7_engine_events.json`）：任務時鐘由疊字跳秒的相位定出（假設截斷顯示，相位分散 0.34–0.40 s），助推器 33 顆、Ship 6 顆引擎圖示逐格判斷亮滅。結果：MECO T+155.1 s（維基 152；速度疊字在 154.4 s 停止加速、155.5 s 到頂，互相印證）、熱分離 Ship 引擎全亮 162.0 s（維基 160；助推器速度 160.3 s 開始下降，點火程序最多早 1.7 s）、返航點火 3→12 顆 165.25 s、返航結束 3→0 顆 218.53 s、著陸點火 0→13 顆 391.11 s、捕捉（速度歸零，同 C77）415.0 s。直播看不到的三項（max-q 節流、熱分離環拋棄、跨音速）改標 unofficial 並記錄搜尋。C28 依新 MECO 重算（觀測窗終點取 MECO−1 s 與速度讀數最後一筆的較小者）。剩下：發射台 WGS84 座標、各航次 UTC 發射時刻、計畫時間軸改標計畫值、Flight 11 軌道根數、perigee 範圍、太空天氣重算 第 2 部分（2026-12-06，Gemini G-03，監督審查 G-03-review-1）：Pad 1 座標改用 FAA OE/AAA 發射塔案件 2021-ASW-4185-OE（第 9、10 項 25°59′45.95″N、97°9′16.94″W，2026-12-06 在瀏覽器核對；NAD83，與 WGS84 差約 1–2 m），與 FCC 實驗執照場址點相差 69.8 m、與 USACE SWG-2013-00381 相差 71.3 m；舊的維基座標偏約 250 m，已移除。Pad 2（V3 航次）找不到獨立座標，暫用 FCC 的軌道發射台場址點，標非正規並記錄搜尋。 |
| C130 | 發射時刻、計畫時間軸與 Flight 11 軌道（規格書 §16.9 的 C96b；Gemini G-02，監督審查 G-02-review-1） | ✅（含非正規／模擬數據）（2026-12-07，CI 全綠於 c95d5ba） | `tests/checkpoints/C130_launch_times_and_orbit.test.ts` | Flight 10、11、13 的發射 UTC 改由 SpaceX 官方任務頁（2026-12-06 在瀏覽器核對原句：6:30、6:23、5:51 p.m. CT）取得，標 sourced；Flight 15 官方頁只有日期，改引 GCAT 22:47:36 UTC，維持非正規並附搜尋紀錄；維基來源移除。Flight 11 的遠地點、傾角與 perigee 範圍其實是 JSR #850 的飛行後獨立估計（不是計畫值），全部改標 unofficial；傾角依審查取 26.4°（GCAT），不確定度涵蓋 26.0–26.5°；導引用的 perigee −1 km 改標 simulated，旗標往下傳。Flight 11、12、13、15 的官方時間軸（All Times Approximate）共 58 個事件全部標為計畫值。傾角改變後，分離點緯度重算為 26.048°（發射台座標同時改為 FAA 一手值），C82 步長報告重產。太空天氣：發射時刻數值未變，指數不需重算 |
| C97 | 載具總體數據（規格書 §16.9；Gemini G-01，監督審查 G-01-review-2） | ✅（含非正規／模擬數據）（2026-12-11，CI 全綠於 f085b06） | `tests/checkpoints/C97_vehicle_sources.test.ts` | 仍為 unofficial 的 22 筆：18 筆的 search_log 補上 C97 複查（G-01 對 SpaceX 官網與 Updates、FAA 2025/04 Tiered EA、2026/01 LC-39A EIS、2026/02 RTLS Tiered EA 逐筆查無），Pad 2 座標 2 筆沿用 G-03、Flight 11 軌道 2 筆沿用 G-02；最低節流 40% 查無一手，維持類比 unofficial；README 計數與規格版次和 CHECKPOINTS.md 一致（測試核對）；§13 總數改 140；C23 說明改為由 C99 提供入口溫度 |
| C99 | Raptor L1 類比重建（規格書 §16.9，監督裁定 19、26；Gemini G-04，監督審查 G-04-review-2） | 進行中（替換與重推完成，MA-004 已寫入；等 CI 全綠與合併同意） | `tests/checkpoints/C99_l1_plausibility.rs`, `tests/checkpoints/C99_internal_state.e2e.ts` | 參考值在 data/reference/raptor/c99_reference_engines.yaml；門檻 泵出口／Pc ≤ 3.04、渦輪壓比 ≤ 2.40。替換紀錄在 data/reports/c99_steps.json，結果在 data/reports/c99_plausibility.json：LOX 泵 3.790（+24.6%）、燃料泵 4.767（+56.7%）、渦輪壓比 2.653／3.057（+10.6%／+27.4%），四項都超出，依裁定 26 標「⚠ 模型調整（超出合理性門檻）」MA-004，門檻與選法都不改。測試斷言比值與模型一致，且「超過門檻 ⇔ 帶旗標」 |
| C107 | 全速域係數表（規格書 §16.9；第 1 部分：Shuttle 稀薄流橋接，Gemini G-05，監督審查 G-05-review-2） | 進行中（第 1 部分完成；全速域係數表、各組橋接的敏感度分析待做） | `tests/checkpoints/C107_shuttle_bridge.rs` | Blanchard、Larman、Moats 1994（JSR 31(4)，NTRS 19960023958）由 12 次 Shuttle 飛行加速度得出的法向、軸向分開橋接式 C̄ = exp[−a (b − log10 Kn)^c] 寫進 vehicle.yaml（aerothermo.bridge\_shuttle\_cn／ca，analog；法向常數依期刊版 0.29981，前身報告 TM-107698 印 0.2998），程式 `rarefied::blanchard_bridge`（Kn 非正或非有限回傳 None）。以 Fig. 11 的 α 40° 端點值重算 C\_N/C\_A 七點 19.383、16.125、9.354、4.064、1.864、1.110、0.904，與圖上 19.38…0.90 相差 ≤ 0.005（門檻事先定）。Orion 參考表（Moss 等 2006，NTRS 20060056443）20 點逐格對照 PDF 影像（Table 2、4、5、6）後寫入 `data/reference/aero/orion_moss2006.yaml`，Cm,cg 由 250 km 的 −0.177 到 75 km 的 −0.0003（Mehta 等 2015 的轉錄順序顛倒，不採用）。剩下：全速域係數表、Starship 攻角下各組橋接參數的敏感度（只報告） |
| C98 | Starbase 大氣與風資料（規格書 §16.9） | 進行中 | `tests/checkpoints/C98_starbase_igra.test.ts`（D-09 已合併；ERA5 萃取已在 data/reference/era5/，接線待 D-85、D-86） | 派工進度見檔頭總覽 |
| C108 | 再入加熱（規格書 §16.9） | 進行中 | `tests/checkpoints/C108_transition_catalytic.rs`、`tests/checkpoints/C108_catalytic_brackets.rs`（D-13、D-90、D-100 已合併；輻射 D-28 待合併） | 派工進度見檔頭總覽 |
| C101 | 氣動類比資料（規格書 §16.9） | 進行中 | `tests/checkpoints/C101_aero_analogs.test.ts`、`tests/checkpoints/C101_ntrs_2011_2020_2008.test.ts`、`tests/checkpoints/C101_jiang2022.test.ts`（D-12、D-29、D-42、D-95、D-98 已合併） | 派工進度見檔頭總覽 |
| C100 | entry.yaml 的 17 個佔位值（規格書 §16.9） | 進行中 | `tests/checkpoints/C100_entry_placeholders.test.ts`（D-21 已合併；整合屬 C76） | 派工進度見檔頭總覽 |
| C105 | 大氣與風（規格書 §16.9） | 進行中 | `tests/checkpoints/C105_atmosphere_transition.rs`、`tests/checkpoints/C105_igra_compare.test.ts`、`tests/checkpoints/C105_wind_turbulence.rs`、`tests/checkpoints/C105_true_atmosphere.rs`、`tests/checkpoints/C105_flight_environment.rs`（D-16、D-18、D-72、D-85、D-86 已合併；D-39 進行中） | 派工進度見檔頭總覽 |
| C126 | 環境與相機（規格書 §16.9） | 進行中 | `tests/checkpoints/C126_terrain.test.ts`（D-20 已合併） | 用 G-31 的數值前先看 Gemini.md「第 9 輪的數值更正」；派工進度見檔頭總覽 |
| C127 | 特效與音效（規格書 §16.9） | 進行中 | `tests/checkpoints/C127_plume_mach_disk.rs`（D-36）。D-49、D-109 的測試還在 duet 分支 | 第 1 部分羽流物理；用 G-30 的數值前先看 Gemini.md「第 9 輪的數值更正」；派工進度見檔頭總覽 |
| C132 | TPS 傳導與熱滲入（規格書 §16.9） | 進行中 | —（Duet D-25；測試在 duet 分支，合併後列出） | 第 1 部分 TPS 傳導獨立模組，打勾要等 C108 與 C76 接線；用 G-28 的數值前先看 Gemini.md「第 9 輪的數值更正」；派工進度見檔頭總覽 |
| C115 | 全任務 E2E（規格書 §16.9） | 進行中 | —（Duet D-50；測試在 duet 分支，合併後列出） | 第 0 部分軌道根數工具；派工進度見檔頭總覽 |
| C116 | 非理想環境蒙地卡羅（規格書 §16.9） | 進行中 | —（Duet D-57；測試在 duet 分支，合併後列出） | 第 0 部分統計工具；派工進度見檔頭總覽 |
| C133 | 噴流分離、TVC 與熄火（規格書 §16.9） | 進行中 | `tests/checkpoints/C133_separation.rs`、`tests/checkpoints/C133_separation_tp1207.rs`、`tests/checkpoints/C133_separation_bell.rs`（D-52 第 0 部分、D-91、D-103 已合併；D-91 的結果：Schmucker 準則對鐘形噴嘴偏高 7.2–22 %） | 第 0 部分噴嘴流分離準則；用 G-29 的數值前先看 Gemini.md「第 9 輪的數值更正」；派工進度見檔頭總覽 |
| C137 | EKF 與感測器誤差（規格書 §16.9） | 進行中 | `tests/checkpoints/C137_ins_ekf.rs`（D-17 已合併） | 派工進度見檔頭總覽 |
| C140 | 其餘感測器規格（規格書 §16.9） | 進行中 | `tests/checkpoints/C140_sensor_records.test.ts`（D-22 已合併；寫入 sensors.yaml 為 D-23，已合併） | 派工進度見檔頭總覽 |
| C93 | 清理（規格書 §16.9） | 進行中 | `tests/checkpoints/C93_conduction_alloc.rs`、`tests/checkpoints/C93_sensor_schedule.rs`、`tests/checkpoints/C93_worker.test.ts`、`tests/checkpoints/C93_coeff_table_alloc.rs`（D-03、D-94 已合併） | 派工進度見檔頭總覽 |
| C102 | 太空級 GNSS 取代有 600 m/s 出口管制限速的 OEM729（規格書 §16.9） | ✅（含非正規／模擬數據）（含類比數據） 2026-12-18（Duet D-05；監督 test-review-2026-12-18-a §2；CI 全綠於 87073a5） | `tests/checkpoints/C102_gnss_sensitivity.rs`、`tests/checkpoints/C102_gnss_single_source.test.ts`（D-05 已合併） | GNSS 規格全部來自單一太空級文件 L3Harris TruTrak-M HDA L31349 p.1（【類比】同級真實硬體，附相似性理由），沒有感測器引用 OEM729；五種壞檔都被拒絕；σ 三種讀法的敏感度只報告。稽核 #21 的 600 m/s 限速問題已解決 |
| C112 | 整合第一段，上升段垂直切片（規格書 §16.9） | ✅（含非正規／模擬數據）（含類比數據）（只報告）（2026-12-22，監督 test-review-2026-12-22-e 第 1 節；CI 全綠於 0efdffa） | `tests/checkpoints/C112_ascent_step.rs`、`C112_booster_flight.rs`、`C112_sim_step.rs` | T−60 s 到熱分離的助推段（監督裁定 28）：三自由度平移加指定姿態（不是算出來的），俯仰、加速度平台、關機速度與熱分離間隔取自 Flight 7（V2，類比），Ship 乾重必須由呼叫端給定；只報告：`data/reports/c112_ascent.json`。已接進 `Sim::step`：呼叫端給 Ship 乾重後才載入，每步呼叫空氣、引擎、氣動力、重力、程式各 4 次；熱分離時啟動一次 Ship 真空導引並計入次數（不往下飛）。Ship 乾重上端由這段飛行自己的熱分離狀態二分求得：`data/reports/c112_ship_dry_mass_range.json`；網頁還沒載入（C41）。姿態動力學、引擎啟動與關機過程未建模。**打勾只代表積分與接線正確，不代表 V3 上升段已驗證**；驗證屬於規格書 §16.6 的 A6 |
| C104 | 地球模型（規格書 §16.9） | 進行中 | `tests/checkpoints/C104_horizons_reference.rs`（D-01、PR #135、PR #140 已合併；另有 C104_earth.rs，檔頭還沒寫 Pass 條件，C56 不收，製作端補上後再列出） | 常數已統一到 `core/src/env/earth.rs`；main 四項全綠後打勾（監督審查 12/22-e）；派工進度見檔頭總覽 |
| C92 | 積分器（規格書 §16.9） | 進行中 | —（Duet D-15，PR #142；測試在 duet 分支，合併後列出） | 監督審查 1 退回，補三件後再審；派工進度見檔頭總覽 |
| C113 | 邊界與 property 測試（規格書 §16.9） | 進行中 | `tests/checkpoints/C113_input_checks.rs`、`tests/checkpoints/C113_env_tower_checks.rs`、`tests/checkpoints/C113_thermo_sensor_vehicle_checks.rs`、`tests/checkpoints/C113_stagnation_checks.rs`，另有 crate 內單元測試（D-06、D-08、D-10、D-11、D-24、D-31、D-65、D-66、D-67、D-68、D-69 已合併；D-15 未合併） | 派工進度見檔頭總覽 |
| C129 | 其餘無效測試（規格書 §16.9） | 進行中 | —（Duet D-102 未合併，合併後會加上 C129 自己的測試檔；C75 的四個測試檔已由 D-101 改完；已合併的五件改在既有測試上：C16、C17、C20、C24、C57、C81（D-02）、C61 等（D-04）、C58、C82、C83、C86（D-19）、C45（D-38）、C76（D-30）改為獨立參考值比對） | 派工進度見檔頭總覽 |
| C138 | 整合後續各段（規格書 §16.9） | 進行中 | `tests/checkpoints/C138_ship_ascent.rs`、`tests/checkpoints/C138_ship_report.rs` | 第一段：Ship 從熱分離到關機，接進 `Sim::step`（監督裁定 29，只報告）。三自由度平移，方向由 C49 真空導引每 1 s 重解，重力為 EGM2008 含帶諧項，關機落在步內。上限情境：全程全推力，已知和 V2 飛行不符。乾重未公開，上端改由這段完整模擬求出（C112 共用同一份），下端只計六具引擎、是計算用下界；另跑 DLR 論文 V2 模型的 126 t（類比，不是 V3 估計值，論文沒有給不確定度）。報告：`data/reports/c138_ship_to_seco.json`。wasm 用時（2026-12-22，Apple M4 Pro、Node 26，因機器而異，不進測試）：一次導引求解中位 1.8 ms、最長 6.2 ms；Ship 段每模擬 1 s 約 42 ms，網頁可跑 10 倍速。主要推力情境（Flight 10 讀數）、助推器分離後各段還沒做。 |
| C90 | 接觸與捕捉的假物理（規格書 §16.9；監督核對 #6；監督裁定 20） | ✅ 2026-12-06（CI 全綠於 d5b5d09） | `tests/checkpoints/C90_tower_supervisor_physics.rs` | 塔臂監督器重寫：分成真值設備與監督器，監督器只看得到每 10 ms 的感測器與通訊時間戳、兩臂角度與開始追蹤時的阻尼器自檢結果，讀不到注入的故障與時間（同一故障在 2 s 與 4 s 注入，偵測延遲 0.39／0.40 s，差一步以內）；追蹤誤差改雙側（臂跑太快也中止）；commit\_margin 真正使用（承諾點後才偵測到的故障判 LateFault）；閉合判定改用 tower.yaml 的 arms.closed\_tolerance（unverified），刪除寫死的 1.0°、0.2、3.0；接觸速度由 Flight 7 直播量得的最終減速 1.223 m/s² 積分到量得的接近速度 0.53 m/s。依裁定 20：預測接觸速度超過硬撞上限就中止的判定移除（上限沒有來源，且 Flight 7 以約 0.53 m/s 成功捕捉，已排除 0.5 m/s 的佔位值），hard\_impact\_speed 刪除佔位值並記錄搜尋，另立 measured.observed\_successful\_contact\_speed（sourced，0.53 m/s，讀數約 0.3–0.8 m/s）作為上限的下限，只報告。C90 測試的監督器設定是測試輸入，不讀佔位值。剩下（P1）：接觸模型改 ECEF／移動有限平面、靜摩擦、掠擦接觸偵測 審查 16 R16-2：LateFault 回報抵達時的速度（臂未完全閉合）；接觸速度等於 Flight 7 量測值是構造結果（初速取成積分回到量測值），只用來報告；阻尼器自檢結果放進監督器的量測；C32 的通過條件改為「中止發生在抵達前至少 commit\_margin」，「中止後無接觸」與阻尼器的物理效應移到 C128／C36。 |
| C91 | 流體、熱力與氣動的數值漏洞（規格書 §16.9，外部稽核 #7、#8、#10、#11） | ✅ 2026-12-06（CI 全綠於 d5b5d09） | `tests/checkpoints/C91_numerical_guards.rs` | 第 1 部分，每項都先確認舊程式失敗：(1) 晃動單擺側向項補乘 cos θ：側向 0.5 g 時平衡角 −0.463648 rad = −atan(0.5)（舊式得 −asin(0.5) = −0.5236）；60° 自由擺週期與完全橢圓積分（AGM）精確解相對差 < 1e−6；擺長可隨液位更新（`set_depth`）；ξ₁₁ 只算一次後快取。(2) `cp_max` 在 M < 1 改用等熵式（舊的正激波皮托式在 M < 0.378 得 NaN），M = 0 為 1，M = 1 兩式一致，M 0–35 全部有限。(3) Tauber 式 (41) 在 V = 0、h∞ = 0 回傳 0（舊式 0/0）。(4) 再入預測器在翻轉高度之上停住時回傳原狀態，不再外插（舊程式外插出 −231,728 m/s）。審查 16 R16-3：`set_depth` 在深度、g 或半徑不為正時回傳錯誤並保留原擺長；cp\_max 改與已知值比對（M 0.5、γ 1.4 時 1.0641；M → ∞ 時 1.8394）。貯箱：`try_step_open` 拒絕液體填滿貯箱或負質量，空液相或空氣相時保持有限（不再 0/0）。Clausius–Clapeyron 與 h\_g 的貯箱熱力學移到 C134 |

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

## 新增（2026-12-01，測試檢視結果，規格書 §15.4）

| 編號 | 內容 |
|---|---|
| C56 | 稽核本檔狀態與規格門檻、CI 一致（修正 C26 被誤標為卡住） |
| C57 | 噴嘴測試改用 C23 燃燒表的 γ |
| C58 | 每個模型推導值附「假設」欄（例：Pc 344 bar 假設 Raptor 3 喉部 = 2019 FAA 引擎喉部），vehicle.yaml 與引擎台都顯示 |
| C59 | US1976 獨立溫度遞減率交叉檢查（驗證手抄的 Table I） |
| C60 | 在執行時步長 50 ms 與 1 ms 下的守恆測試 |
| C61 | Bond 數門檻與推進劑入口溫度 ±20% 敏感度掃描 |
| C62 | 發佈前稽核：畫面上每個數字與模型尺寸都有來源或標示 |

變更：C48 需含 0.1 ms 接觸子步進且每個外層步 ≤ 80 µs；C40 先確認已安裝 Blender；C44 改為公開發佈。總數 62。

## 新增（2026-12-01，使用者要求，規格書 §15.5）：3D 模型細分

| 編號 | 內容 |
|---|---|
| C63 | 工具鏈：build123d/CadQuery、無頭 Blender、glTF 驗證器（含純 CAD 備援） |
| C64 | 參考照片目錄與尺寸表：每個尺寸附來源 id，或標「依照片估計」並寫明比例基準 |
| C65 | Super Heavy 模型 |
| C66 | Ship 模型（含襟翼與隔熱瓦） |
| C67 | Raptor 3 海平面版與 RVac CAD，含 1/4 剖面（C38 沿用） |
| C68 | 發射塔桁架與發射台 |
| C69 | 捕捉臂與滑車，樞軸位置符合 §6.5 運動學 |
| C70 | PBR 材質與法線貼圖烘焙 |
| C71 | 三層 LOD 與 glTF 匯出 |
| C72 | 場景整合：模型原點與物理座標差 ≤ 1 cm |

每個建模 checkpoint 兩項測試：有來源的尺寸與尺寸表差 ≤ 0.5%；未標示的尺寸數量為 0。G 組順序：C63、C64、C65–C69、C70、C71、C72，接著 C39、C40、C43、C62、C44。總數 72。

## 新增（2026-12-05，外部稽核報告與 3D 高仿，規格書 §16.9）

外部稽核、覆檢報告與監督裁定 19–22 排成 C88–C140，總數 140（規格 rev 347）。優先等級、依賴與順序以規格書 §16.9 為準。「併入 Cxx」的列保留編號但不單獨打勾。依裁定 21，C65–C68 的 GLB 作廢、改回待補依據；C63 重新定義為 M0、C64 為 M1。

| 編號 | 優先 | 內容 | 狀態 |
|---|---|---|---|
| C103 | — | 拆散或併入（規格 rev 347） | 併入 C108、C64、C134 |
| C106 | P1 | 剛體與結構 | 待做 |
| C109 | P1 | 啟停暫態與 NPSH | 待做 |
| C110 | P1 | 晃動回耦合 6DOF | 待做 |
| C111 | P1 | 姿態控制與大氣段導引 | 待做 |
| C114 | — | 拆散或併入（規格 rev 347） | 併入各子系統 |
| C117 | P1 | 推進故障注入 | 待做 |
| C118 | — | 拆散或併入（規格 rev 347） | 併入 C109 |
| C119 | P1 | 嚴格留出驗證 | 待做 |
| C120 | P1 | Super Heavy V3 | 待做 |
| C121 | P1 | Ship V3 | 待做 |
| C122 | P1 | Raptor 3 與 RVac 3 外觀資產 | 待做 |
| C123 | P1 | 塔、發射台與快速斷接臂 | 待做 |
| C124 | P1 | 捕捉臂與滑車 | 待做 |
| C125 | P1 | Raptor 3 內部剖面 | 待做 |
| C128 | P1 | 接觸模型 | 待做 |
| C131 | P1 | 稀薄流力矩、熱分離羽流衝擊與羽流誘導分離、發射台地面效應 | 待做 |
| C134 | P1 | 貯箱熱力與管路 | 待做 |
| C135 | P1 | 助推器返航、著陸與捕捉 | 待做 |
| C136 | P1 | Ship 再入與翻轉 | 待做 |
| C139 | P1 | 其他故障注入 | 待做 |
