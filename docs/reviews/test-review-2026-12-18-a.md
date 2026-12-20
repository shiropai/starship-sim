# 監督審查 2026-12-18-a：第 6 輪合併後的 CH 完成判定

審查者：監督（測試品質）｜範圍：main 87073a5（CI 四項全綠）、3a1cfc8、5babe14｜依據：規格書 §16.9 各 CH 的「範圍」與「完成條件」欄

## 1. 5 個測試新增的 Pass 標頭（C56）
C93_conduction_alloc、C102_gnss_sensitivity、C105_atmosphere_transition、C105_wind_turbulence、C133_separation：只加註解，斷言未改。逐條對照各檔的測試函式，Pass 敘述都有對應的測試（例如 C105_atmosphere_transition 的「真值與名目大氣分離」「日期輸入取自設定」「非法輸入回傳錯誤」各有一個測試函式），沒有寫出測試沒做的事。**通過。**

## 2. 可打勾
**C102 → ✅（含類比數據）。** 完成條件「sensors.yaml 的 GNSS 規格來自單一太空級文件」由 `C102_gnss_single_source.test.ts` 證明：每筆 GNSS 參數對照 G-06 審查 1 核對過的 L3Harris TruTrak-M HDA L31349 第 1 頁數值，標 analog 並附相似性理由，沒有感測器引用 OEM729（repo 中 OEM729 只出現在說明取代理由的文字裡）；換文件、拿掉 analog、拿掉相似性理由、引用 OEM729、改動數值五種壞檔都被拒絕（C95 模式）。σ 敏感度是 report-only，報告與提交檔一致。依賴「無」。CI 在 87073a5 全綠。稽核 #21 的 OEM729 600 m/s 限速問題已解決。

## 3. 不可打勾
**C137：維持進行中。** 「NEES 在模型失配下仍可判定」已做到（四種失配案例在跑之前寫定預期分類），耦合鏈與飽和也已測。缺的是規格範圍內的項目：
- (a) 陀螺偏差、偏差隨機游走、延遲與量化目前是**測試輸入，不是車輛值**；延遲與量化設為 0（【找不到】）。D-83（STIM377H，Safran TS1673 rev.4）已派發，會把偏差、偏差穩定度、隨機游走補成 sensors.yaml 欄位；規格書若有延遲與解析度也一併填入。D-83 合併後，C137 改讀這些欄位重跑（UPDATE_C137=1），規格書沒有的才保留【找不到】並附 search_log。
- (b) 黑障時段用 Orion EFT-1 的 EI+33～187 s（【類比】）。D-73 已整合的資料顯示 SpaceX 說過 Starlink 在再入全程提供即時遙測（Flight 3、4 等，非 V3），但那是 Ku 頻段；GNSS 是 L 頻段，臨界電子密度與頻率平方成正比，不能直接推論 GNSS 不中斷。要求：C137 加一個 report-only 敏感度，跑「無黑障」與「Orion 時段」兩端，並列 RAM C 頻率換算（【推導】）的說明；V3 沒有一手時間戳，維持情境輸入。
- 完成上述兩項且 CI 全綠後可打勾（含類比數據）。

**C93：維持進行中。** 稽核 #13 列的熱路徑配置有兩處：`Wall::step`（D-03 已修，C93_conduction_alloc 已證明）與 `CoeffTable::eval`（`core/src/aero/table.rs:35–36、52` 仍每次查詢 `vec!` 配置 2 + 2^{n_d} 個 Vec）。後者沒修也沒測。要求新派工：`CoeffTable::eval` 改成不配置（維度上限用固定陣列，超出維度回傳錯誤）；測試照 C93_conduction_alloc 的做法，用計數配置器證明暖機後 0 次配置，並與舊實作逐位元一致；舊實作必須被同一個計數器抓到。其他項目（owedMs、setTimeScale、錯誤傳遞、序號環繞、感測器漂移、負延遲）都已有測試。

**C101：維持進行中。** 資料檔與稽核測試合格，但規格範圍的 Orion 與 X-38 橋接、以及 SLS 與 Ares I 的部分來源還沒讀：BIBB2011（NTRS 20110013644）、SHEA2020（NTRS 20200002382）、DWW2008 都是 NTRS 可取得但標「not read」；JIANG2022（Entropy 24(6) 836，MDPI 開放取用）Duet 環境連不到。要求新派工：Duet 讀三份 NTRS 文件並轉錄有用的值（附頁碼與不確定度），JIANG2022 交 Gemini 取得。讀完仍找不到的標【找不到】並附 search_log，之後即可打勾。

**其餘 CH 仍有未完成的派工，不判定：** C98、C105（D-39、D-85、D-86）、C100（D-93）、C108（D-28、D-90）、C113（D-15、D-66）、C126（D-37）、C133（D-91）、C140（D-83）。

## 4. CI 備註
3a1cfc8 與 cb43ead 檢查時 cargo test 仍在跑；打勾 C102 用 87073a5 的全綠結果。
