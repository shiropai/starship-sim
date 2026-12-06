# G-06：C102 太空級 GNSS 接收機規格（取代 OEM729）

派工日期：2026-12-05　完成日期：2026-12-06

## 摘要
共 19 筆：一手 0 筆、非正規 0 筆、類比 16 筆（全部出自同一份官方一手太空／運載火箭級 GNSS 規格書：L3Harris TruTrak-M HDA，文件編號 L31349，2025-11，無 COCOM 速度與高度限制）、推導 2 筆（依 GUM JCGM 100:2008 §4.3.7 由同一份文件上限值轉換為 1σ）、找不到 1 筆（SpaceX Starship V3 實機 GNSS 接收機型號與規格未公開）。

## 結果

> 單一規格文件說明：本表第 #1–#18 筆（除 #3、#5 為依 GUM 標準由 #2、#4 推導外，其餘 16 筆【類比】規格）**全部出自同一份公開官方規格書**：L3Harris Technologies, Inc., *TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications*（文件編號 `L31349`，2025 年 11 月，標註 `NON-EXPORT CONTROLLED`）。該接收機專為運載火箭與軌道載具設計（`space launch vehicles and orbital platforms`），支援由地表（0 m）至 8,000 km 高度、速度 > 10 km/s、加速度 > 100 m/s²，完全無商規接收機之 COCOM 600 m/s 與 18 km 限制。

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/sensors.yaml`：`sensors[0].sample_rate`（`sh_nav_altitude`）、`sensors[1].sample_rate`（`sh_nav_speed`）、`sensors[12].sample_rate`（`ss_nav_altitude`）、`sensors[13].sample_rate`（`ss_nav_speed`）— PVT 與 LOS 觀測量更新率 | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 10 | Hz | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（KEY FEATURES AND BENEFITS） | "Position, Velocity and Time (PVT) Data: Outputs PVT data at a frequency of 10 Hz for enhanced performance"; "Line-of-Sight (LOS) Observables: Delivering line-of-sight (LOS) observables, including Pseudorange and Carrier Phase at 10 Hz" | 2026-12-06 |
| 2 | `data/sensors.yaml`：`sensors[0].noise_sigma`（`sh_nav_altitude`）、`sensors[12].noise_sigma`（`ss_nav_altitude`）— 位置精度標稱上限（原始規格書未標明 σ 倍數） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | < 20 | m | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Accuracy → Position） | "SYSTEM CHARACTERISTICS \| SPECIFICATION \| Accuracy \| Position \| < 20 m" | 2026-12-06 |
| 3 | `data/sensors.yaml`：`sensors[0].noise_sigma`（`sh_nav_altitude`）、`sensors[12].noise_sigma`（`ss_nav_altitude`）— 位置／高度 1σ 雜訊（GUM 均勻分布換算） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 11.55 | m | 【推導】 | standard | 由 #2（L3Harris TruTrak-M HDA, L31349, 2025-11, p. 1）依 JCGM 100:2008 (GUM) §4.3.7 均勻分布換算（與 `data/sensors.yaml` 現有 Taber 2911 / AMI 175 規則一致） | p. 1（見 #2）；JCGM 100:2008 §4.3.7 | "Position \| < 20 m"（以未標分布之半寬上限 a = 20 m 計算 σ = a / √3 = 11.547 m，四捨五入為 11.55 m） | 2026-12-06 |
| 4 | `data/sensors.yaml`：`sensors[1].noise_sigma`（`sh_nav_speed`）、`sensors[13].noise_sigma`（`ss_nav_speed`）— 速度精度標稱上限（原始規格書未標明 σ 倍數） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | < 0.9 | m/s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Accuracy → Velocity） | "SYSTEM CHARACTERISTICS \| SPECIFICATION \| Accuracy \| Velocity \| < 0.9 m/s" | 2026-12-06 |
| 5 | `data/sensors.yaml`：`sensors[1].noise_sigma`（`sh_nav_speed`）、`sensors[13].noise_sigma`（`ss_nav_speed`）— 速度 1σ 雜訊（GUM 均勻分布換算） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 0.52 | m/s | 【推導】 | standard | 由 #4（L3Harris TruTrak-M HDA, L31349, 2025-11, p. 1）依 JCGM 100:2008 (GUM) §4.3.7 均勻分布換算（與 `data/sensors.yaml` 現有 Taber 2911 / AMI 175 規則一致） | p. 1（見 #4）；JCGM 100:2008 §4.3.7 | "Velocity \| < 0.9 m/s"（以未標分布之半寬上限 a = 0.9 m/s 計算 σ = a / √3 = 0.5196 m/s，四捨五入為 0.52 m/s） | 2026-12-06 |
| 6 | `data/sensors.yaml`：`sensors[0].range_min`（`sh_nav_altitude`）、`sensors[12].range_min`（`ss_nav_altitude`）— 可用高度下限（地表起算） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 0 | m | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（Overview） | "This receiver excels at navigating and tracking GPS signals from Earth's surface to orbital altitudes at hypersonic speeds, delivering both a position, velocity and time solution and line-of-sight observables." | 2026-12-06 |
| 7 | `data/sensors.yaml`：`sensors[0].range_max`（`sh_nav_altitude`）、`sensors[12].range_max`（`ss_nav_altitude`）— 可用高度上限（無 COCOM 18 km 限制） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 8000000 | m | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（KEY FEATURES AND BENEFITS → Super High-Altitude Navigation） | "Super High-Altitude Navigation: Accurate navigation at altitudes up to 8000 Km" | 2026-12-06 |
| 8 | `data/sensors.yaml`：`sensors[1].range_min`（`sh_nav_speed`）、`sensors[13].range_min`（`ss_nav_speed`）— 可用速度下限（地表靜止起算） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 0 | m/s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（Overview） | "This receiver excels at navigating and tracking GPS signals from Earth's surface to orbital altitudes at hypersonic speeds, delivering both a position, velocity and time solution and line-of-sight observables." | 2026-12-06 |
| 9 | `data/sensors.yaml`：`sensors[1].range_max`（`sh_nav_speed`）、`sensors[13].range_max`（`ss_nav_speed`）— 可用速度上限（無 COCOM 600 m/s 限制） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | > 10000 | m/s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Dynamics → Maximum Velocity） | "Dynamics \| Maximum Velocity \| > 10 km/s" | 2026-12-06 |
| 10 | `data/sensors.yaml`（C102 / C137 GNSS 新增欄位）— 冷啟動首次定位時間（Cold Start TTFF） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | ≤ 120 | s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，TTFF → Cold Start） | "TTFF \| Cold Start \| ≤ 120 sec" | 2026-12-06 |
| 11 | `data/sensors.yaml`（C102 / C137 GNSS 失鎖重捕獲參數）— 訊號中斷 30 秒後重捕獲時間（Reacquisition） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | ≤ 5 | s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，TTFF → Reacquisition） | "TTFF \| Reacquisition \| ≤ 5 sec (30-sec outage)" | 2026-12-06 |
| 12 | `data/sensors.yaml`（C102 / C137 動態包絡參數）— 可用最大加速度（Maximum Acceleration） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | > 100 | m/s^2 | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Dynamics → Maximum Acceleration） | "Dynamics \| Maximum Acceleration \| > 100 m/s2" | 2026-12-06 |
| 13 | `data/sensors.yaml`（C137 緊耦合 EKF 原始觀測量精度）— 偽距（Pseudorange）精度 | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | < 2.59 | m | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Accuracy → Pseudorange (PR)） | "Accuracy \| Pseudorange (PR) \| < 2.59 m" | 2026-12-06 |
| 14 | `data/sensors.yaml`（C137 緊耦合 EKF 原始觀測量精度）— 距離變化率（Delta Range Rate）精度 | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | < 0.03 | m/s | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Accuracy → Delta Range Rate (DRR)） | "Accuracy \| Delta Range Rate (DRR) \| < 0.03 m/s" | 2026-12-06 |
| 15 | `data/sensors.yaml`（C102 時間同步參數）— UTC 時間精度（Time Accuracy） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | < 52 | ns | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Accuracy → Time (UTC)） | "Accuracy \| Time (UTC) \| < 52 ns" | 2026-12-06 |
| 16 | `data/sensors.yaml`（C102 接收機訊號體制）— 雙頻段與追蹤訊號（Dual Frequency） | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | L1 & L2 (C/A, Y, M) | — | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（KEY FEATURES AND BENEFITS → Dual Frequency） | "Dual Frequency: Tracks C/A, Y and M signals on both L1 and L2 frequencies for robust navigation" | 2026-12-06 |
| 17 | `data/sensors.yaml`（C102 / C137 射頻靈敏度）— 冷啟動／溫啟動／追蹤靈敏度 | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | -140 / -143 / -152 | dBm | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（SYSTEM CHARACTERISTICS 表，Sensitivity） | "Sensitivity \| Cold Start \| -140 dBm \| Warm Start \| -143 dBm \| Tracking \| -152 dBm" | 2026-12-06 |
| 18 | `data/sensors.yaml`（C102 物理、環境與介面規格）— 重量／追蹤功耗／工作溫度／時間脈衝與串列介面 | Super Heavy V3 / Starship V3（類比：L3Harris TruTrak-M HDA） | 38 g；2.0 W（L1+L2 連續追蹤）；-40 至 +85 °C；1 pps 或 10 pps 輸出；4 CMOS / 1 RS232（最高 460 KBps） | — | 【類比】 | primary | TRUTRAK-M HDA: M-Code GPS receiver for high dynamic applications (Doc. L31349), L3Harris Technologies, Inc., 2025-11, https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf | p. 1（PHYSICAL CHARACTERISTICS、Power Consumption）、p. 2（HARDWARE Interface） | "Weight \| 38 grams"; "Temperature Operating Range \| -40°C to +85°C"; "Tracking (L1 + L2 continuous mode) \| 2.0 W"; "Time events \| 1 pps in \| 1 pps or 10 pps out"; "Communication Ports \| 4 CMOS Up to 460 KBps \| 1 RS232 Up to 460 KBps" | 2026-12-06 |
| 19 | `data/sensors.yaml`：`sensors[0]`、`sensors[1]`、`sensors[12]`、`sensors[13]` 之 SpaceX 實機 GNSS 接收機型號與實測精度 | Super Heavy V3 / Starship V3 | N/A | — | 【找不到】 | — | SpaceX 官方文件未公開 Starship / Super Heavy 實機 GNSS 硬體型號與精度（詳見 `search_log`） | — | — | 2026-12-06 |

## search_log

### 1. SpaceX Starship V3 實機 GNSS 接收機型號與規格（#19【找不到】）
- **查核現有 repo 紀錄**：`data/sensors.yaml`（Re-audit #23，2026-12-05）已確認 SpaceX 官方直播疊字（Flight 7 `F7_WEBCAST`）僅證明助推器與飛船具高度與速度導航輸出，SpaceX 各次試飛官方頁（S5a, S6a, S10–S15）均未揭露 GNSS 接收機型號、量測範圍或精度。
- **補充查證**：檢索 NASA NTRS / UNOOSA 公開發射載具 GNSS 簡報（`NASA GNSS Space User Update`, ICG-14, 2019）與公開航太文獻，均無 SpaceX Starship 實機 GNSS 型號揭露；依 C102 規格要求，維持以同級真實太空／運載火箭級硬體作為【類比】來源。

### 2. 太空級與運載火箭級 GNSS 接收機公開規格書篩選紀錄（單一文件完整性評估）
為滿足 G-06 通過條件（更新率、位置精度、速度精度、冷啟動時間、可用速度、可用高度六項參數**全部出自同一份公開官方規格書**，且無 COCOM 600 m/s 與 18 km 限制），本次共檢索並逐頁核對 13 份官方 PDF 規格書，結果如下：

1. **L3Harris TruTrak-M HDA**（`https://www.l3harris.com/sites/default/files/2025-12/L3Harris-TruTrak-M-HDA-spec-sheet.pdf`，Doc. `L31349`，2025-11）— **【入選，唯一單一文件涵蓋全六項＋運載火箭高動態】**：
   - 關鍵字：`"launch vehicle" OR "rocket" OR "re-entry" OR "high dynamics" space GNSS receiver datasheet filetype:pdf "Hz" "m/s"`、`"TruTrak-M HDA" L3Harris`。
   - 結果：2 頁官方規格書，明確標示適用於 `space launch vehicles and orbital platforms`，從地表至 8,000 km 高度、速度 > 10 km/s、加速度 > 100 m/s²、雙頻 L1/L2、10 Hz PVT 與 LOS 觀測量輸出、位置 < 20 m（PR < 2.59 m）、速度 < 0.9 m/s（DRR < 0.03 m/s）、冷啟動 ≤ 120 s、30 秒斷訊重捕獲 ≤ 5 s。六項必要參數 100% 齊全於第 1 頁。
2. **Beyond Gravity (RUAG) PODRIX**（`https://www.beyondgravity.com/sites/default/files/media_document/2024-04/BG_PODRIX_GNSS_Receiver%20spaceborne_Satellite_RX_V1.0.pdf`，V1.0，2024-04）— **不完整，未入選**：
   - 關鍵字：`"PODRIX" datasheet pdf GNSS "cold start" OR "TTFF" OR "velocity"`。
   - 結果：有位置 `< 1.0 m 3D rms`、速度 `< 2 mm/s 3D rms`、冷啟動 `< 15 min GPS`、軌道輻射範圍 `300 and 1500 km`（p. 3），但**缺少明確數值更新率**（p. 2 僅寫 `Configurable data rate per measurement type`）且**未標明最大可用速度**。
3. **Beyond Gravity LEORIX**（`https://www.beyondgravity.com/sites/default/files/media_document/2024-04/BG_LEORIX_GNSS_Navigation%20Receiver%20Satellite%20Low%20earth%20orbit_RX.pdf`，V1.0，2024-04）— **不完整，未入選**：
   - 結果：同 PODRIX，缺少明確數值更新率與最大可用速度。
4. **Beyond Gravity FoX NavRIX GEO**（`https://www.beyondgravity.com/sites/default/files/media_document/2026-02/FoX_NavRIX_GEO_Datasheet_Satellites.pdf`，Iss. G1）— **不完整，未入選**：
   - 結果：僅提供 GEO 溫啟動（`< 15 min`），缺冷啟動時間、更新率與最大速度。
5. **SSTL SGR-Ligo**（`https://www.sstl.co.uk/getmedia/7e2f54e3-eadf-40c0-b9ab-6a5ccb6d2894/SRG-Ligo_Space_GNSS_Receiver_Data_Sheet_v04_2pages.pdf`，v04）與 **SSTL SGR-Axio**（`https://www.sstl.co.uk/getmedia/28f193a8-95b2-41ab-9688-a1974bffcbb8/SGR-Axio-Datasheet-2018-V2.pdf`，2018-V2）— **不完整，未入選**：
   - 關鍵字：`"SGR-Axio" OR "SGR-07" OR "SGR-LIGO" datasheet pdf "cold start" OR "TTFF" velocity accuracy`。
   - 結果：兩份規格書皆有典型位置 5 m、速度 10 cm/s、TTFF（NVRAM）120 s，但**均缺少更新率、無 NVRAM 冷啟動時間、最大可用速度與高度上限**。
6. **Rakon GNSS Receiver SINGLE**（`https://www.rakon.com/hubfs/Files/Product%20datasheets/SYSTEM/SYSTEM%20NS%20GNSS%20Receiver%20SINGLE.pdf`，Issue A1，2024-11-15）— **不完整，未入選**：
   - 結果：有 10 Hz PVT、位置 1.2 m RMS（800 km 測試條件）、速度 3 cm/s RMS、冷啟動 45 s，但**未標明最大可用速度與可用高度範圍**（僅列 LEO 與 800 km 測試條件）。
7. **NewSpace Systems Gemini-SR5 / Gemini-MR28**（`https://www.newspacesystems.com/wp-content/uploads/2026/08/Gemini-Gps-GNSS-Receivers-and-Antennas-20260825.pdf`，Version 26.08，2026-08）— **不完整，未入選**：
   - 結果：有 1σ 位置 `< 1.5 m SEP`、速度 `< 0.05 m/s`、更新率最高 `20 Hz`、TTFF `50 s`（未區分冷／溫啟動），但**未標明最大可用速度與高度數值**（僅寫 `allows for space altitude and velocity use cases`）。
8. **AAC Clyde Space (SpaceQuest) GNSS-701 / GPS-701**（`https://www.aac-clyde.space/wp-content/uploads/2021/11/GNSS-701.pdf`，2022-05；`https://www.aac-clyde.space/wp-content/uploads/2021/11/GPS_701_Datasheet_20180810_17a1fe01a8.pdf`，2018-08）— **不完整，未入選**：
   - 結果：有位置 1.5 m / < 5 m、速度 < 0.03 / < 0.10 m/s RMS、冷啟動 40 s / 90 s，但**缺少 PVT 更新率**（僅列 1 Hz PPS）及**可用速度與高度數值**。
9. **GMV Sextans（Microlaunchers 版）**（`https://www.gmv.com/en/docs/sextans-gmvs-brochure-microlaunchers`）— **不完整，未入選**：
   - 結果：有 1–10 Hz、10 m 與 0.25 m/s（LSQ）、5 min 冷啟動、重捕獲 < 8 s，但**缺少最大可用速度與高度上限數值**。
10. **Accord Software & Systems ACC-G3IR-LV**（`https://www.accord-soft.com/assets/image/products/ACC_IR3_LV/ACC_IR3_LV.pdf`，Ver. 2.0，2022-03）— **不完整，未入選**：
    - 結果：專為運載火箭設計，有 1 Hz、1σ 10 m / 0.2 m/s、冷啟動 50 s、速度 10 km/s、加速度 10 g、加加速度 7 g/s，但**未標明可用高度上限**。
11. **General Dynamics Sentinel M-Code GPS Receiver**（`https://gdmissionsystems.com/-/media/general-dynamics/space-and-intelligence-systems/pdf/space-sentinel-m-code-gps-receiver-datasheet.ashx`，2022）— **不完整，未入選**：
    - 結果：有 1σ 位置 4.0 m（< 1 m 典型）、速度 < 2 cm/s（< 0.5 cm/s 典型）、LEO 冷啟動 < 10 min（4 min 典型）、速度至 16,000 m/s、高度 200–45,000 km，但**缺少 PVT 更新率**且加速度上限僅 1G。
12. **General Dynamics Explorer GPS Spaceborne Receiver**（`https://gdmissionsystems.com/-/media/general-dynamics/space-and-intelligence-systems/pdf/space-explorer-gps-receiver-datasheet.ashx`，Doc. `D-EXPLORER-05-0626`，2026）— **六項齊全但僅適用於衛星軌道，列為備選參考**：
    - 結果：1 Hz、LEO 1σ 位置 < 15 m、速度 < 0.1 m/s、LEO TTFF < 10 min（典型 4 min）、速度至 16,000 m/s、高度 LEO 160–2,000 km 至 GEO 35,786 km。未選為主規格之理由：高度下限自 160 km 起（未涵蓋地表發射段）、加速度僅標註 `1G+`（不足以覆蓋運載火箭 4–5 g 上升／再入）、單頻 L1、僅 1 Hz，且表頭標示 `Preliminary Performance Characteristics`。
13. **SkyFox Labs piNAV-NG（Flight Model）**（`https://www.skyfoxlabs.com/pdf/piNAV-NG_Datasheet_rev_F.pdf`，Rev. F，2018）— **六項齊全但屬單頻 1 Hz 立方衛星級，列為備選參考**：
    - 結果：1 Hz、水平位置精度 10 m（2σ，另計 LEO 動態應力誤差 2 m，且不含電離層／對流層延遲）、速度精度 10 cm/s（2σ）、冷啟動 90 s（典型）、速度 0–9 km/s（飛行版；工程版限 500 m/s）、高度 0–3,600 km（WGS84 以上）、加速度 0–5 g。未選為主規格之理由：僅為 24 g 立方衛星單頻 L1 C/A 接收機、更新率僅 1 Hz、位置精度僅標水平分量（且排除大氣／電離層延遲）、最大加速度 5 g 貼近 Starship 再入邊界。

## 推導與類比說明

### 【類比】說明（#1、#2、#4、#6–#18）
- **參考系統**：L3Harris Technologies, Inc. **TruTrak-M HDA**（High Dynamics Application，文件編號 `L31349`，2025 年 11 月），雙頻 L1/L2 高動態航太／運載火箭級 GPS 接收機。
- **與 Starship / Super Heavy 之相似性理由**：
  1. **同級任務包絡（地表發射→高超音速上升→軌道→再入）**：規格書第 1 頁明確定位於 `space launch vehicles and orbital platforms` 與 `from Earth's surface to orbital altitudes at hypersonic speeds`，其可用高度 0–8,000 km、可用速度 > 10 km/s、可用加速度 > 100 m/s²（> 10.2 g）完整涵蓋 Super Heavy（0–200 km、0–3,000 m/s）與 Starship Ship（0–400 km、0–8,500 m/s）全任務包絡，徹底消除原 `NOVATEL_OEM729` 之 600 m/s 出口管制限速缺陷。
  2. **同級運載火箭雙頻架構**：支援 L1 與 L2 雙頻（可消除電離層一階延遲），且同時輸出 10 Hz PVT 解算與 10 Hz 原始視線觀測量（偽距、載波相位），符合現代重型運載火箭（如 NASA SLS 上升段亦採用 L1/L2 M-Code 作為上升追蹤與自主終止系統主接收機，見 UNOOSA ICG-14 NASA 簡報）與 INS/GNSS 融合 EKF（C137）的同級硬體類別。
  3. **明確界線**：SpaceX 從未公開 Starship 所使用的 GNSS 接收機型號，採用 TruTrak-M HDA 僅代表同級真實運載火箭航太硬體類比，**不代表主張 SpaceX 實機採用該型號或軍規 M-Code 金鑰（EKMS）**。
- **規格書限制與透明揭露**：
  1. 該規格書 `Accuracy` 欄（p. 1）僅標註 `< 20 m` 與 `< 0.9 m/s`，**未明文標示統計定義**（未註明為 1σ、3D RMS、95% 或硬性上限）。
  2. 規格書第 1 頁頁尾含有一處廠商排版遺留字樣（`BANNER PLACEHOLDER...`），但不影響其作為 `l3harris.com` 官方網站發布之正式文件（編號 `L31349`，2025-11）與數據有效性。
  3. 規格書標明由地表（`Earth's surface`，0 m）起算，未另列低於海平面之負高度下限（如 `-100 m`）。

### 【推導】說明（#3、#5）
- **#3 位置／高度 1σ 雜訊（`11.55 m`）**：
  - 公式：$\sigma_{\text{pos}} = a_{\text{pos}} / \sqrt{3}$
  - 依據：JCGM 100:2008（GUM）§4.3.7（規格書僅提供上限範圍 $\pm a$ 而未敘明機率分布時，採均勻分布換算標準不確定度；此為 `data/sensors.yaml` 中 `TABER_2911` 與 `AMI_175` 已採行之專案慣例）。
  - 輸入來源：$a_{\text{pos}} = 20\text{ m}$，來自 #2（L3Harris TruTrak-M HDA, Doc. L31349, p. 1, `Position < 20 m`）。
  - 計算：$20 / \sqrt{3} = 11.5470\text{ m} \approx 11.55\text{ m}$。
  - 保守替代值：若製作端選擇直接以規格書標稱上限作為 1σ 保守界（不除 $\sqrt{3}$），則直接取 `20 m`（見 #2）。
- **#5 速度 1σ 雜訊（`0.52 m/s`）**：
  - 公式：$\sigma_{v} = a_{v} / \sqrt{3}$
  - 依據：JCGM 100:2008（GUM）§4.3.7。
  - 輸入來源：$a_{v} = 0.9\text{ m/s}$，來自 #4（L3Harris TruTrak-M HDA, Doc. L31349, p. 1, `Velocity < 0.9 m/s`）。
  - 計算：$0.9 / \sqrt{3} = 0.5196\text{ m/s} \approx 0.52\text{ m/s}$。
  - 保守替代值：若直接以規格書標稱上限作為 1σ 保守界，則取 `0.9 m/s`（見 #4）；若 C137 改採緊耦合 EKF（直接融合 10 Hz LOS 原始觀測量），則原始偽距與距離變化率上限分別為 `< 2.59 m`（#13，GUM 1σ 約 `1.50 m`）與 `< 0.03 m/s`（#14，GUM 1σ 約 `0.017 m/s`）。

## 給製作端的建議

1. **`data/sensors.yaml` 來源替換與 4 組導航感測器更新**：
   - 建議在 `data/sensors.yaml` 的 `sources:` 區塊新增 `L3HARRIS_TRUTRAK_M_HDA`（`kind: primary`，引用 `L3Harris-TruTrak-M-HDA-spec-sheet.pdf`，Doc. `L31349`，2025-11），並移除 `NOVATEL_OEM729`（因其 600 m/s 出口管制限速不適用於軌道／亞軌道運載火箭）。
   - 同步更新以下 4 組感測器：
     - `sensors[0]`（`sh_nav_altitude`）與 `sensors[12]`（`ss_nav_altitude`）：
       - `sample_rate`：`100 Hz` → `10 Hz`（`status: analog`）
       - `range_min`：由 `unverified`（`placeholder: -100`）改為 `0 m`（`status: analog`；若 UI 顯示需要 `-100 m` 負海拔餘裕，請區分感測器硬體範圍與顯示範圍，因規格書係由地表 0 m 起算）
       - `range_max`：由 `unverified`（`placeholder: 200000` / `400000`）改為 `8000000 m`（`status: analog`，8,000 km，覆蓋助推器與飛船全包絡，徹底清除這四項 `unverified` 佔位值）
       - `noise_sigma`：`1.2 m` → `11.55 m`（依 GUM §4.3.7 由 `< 20 m` 換算，與 `TABER_2911`/`AMI_175` 一致；或保守取 `20 m`）
     - `sensors[1]`（`sh_nav_speed`）與 `sensors[13]`（`ss_nav_speed`）：
       - `sample_rate`：`100 Hz` → `10 Hz`（`status: analog`）
       - `range_min`：由 `unverified`（`placeholder: 0`）改為 `0 m/s`（`status: analog`）
       - `range_max`：由 `unverified`（`placeholder: 3000` / `8500`）改為 `10000 m/s`（`status: analog`，採規格書 `> 10 km/s` 之保守保證下界，已涵蓋 Ship 8,500 m/s）
       - `noise_sigma`：`0.03 m/s` → `0.52 m/s`（依 GUM §4.3.7 由 `< 0.9 m/s` 換算；或保守取 `0.9 m/s`）
2. **連鎖更新下游衍生感測器 `sensors[24]`（`ss_dynamic_pressure`）**：
   - `data/sensors.yaml` 第 1421–1550 行的 `ss_dynamic_pressure` 明確依賴 `sensors[1].sample_rate` 與 `sensors[13].noise_sigma`（目前註解仍寫死 `NovAtel OEM729`、`100 Hz`、`0.03 m/s`）：
     - `sample_rate` 應隨 `sensors[1].sample_rate` 連動更新為 `10 Hz`，並更新 `method` 文字。
     - `noise_sigma` 與 `bias_budget.terms.speed_noise`（於 Flight 7 max-q 狀態 $\rho = 0.4885\text{ kg/m}^3$、$v = 316.5\text{ m/s}$）：
       - 若採用 GUM 換算 $\sigma_v = 0.5196\text{ m/s}$，則 $\sigma_q = \rho v \sigma_v = 80.34\text{ Pa}$（`bias_budget.terms.total` RSS 由 `459 Pa` 略升至 `466 Pa`，仍由大氣密度誤差 `396 Pa` 與風場誤差 `232 Pa` 主導）。
       - 若採用保守上限 $\sigma_v = 0.9\text{ m/s}$，則 $\sigma_q = 139.15\text{ Pa}$（`bias_budget.terms.total` 為 `480 Pa`）。
       - 請製作端整合 C102 時一併重算並清除第 1434、1458、1517 行中對 `OEM729` 的殘留敘述。
3. **供 C137（含電漿黑障之 EKF）使用的重捕獲與冷啟動參數**：
   - TruTrak-M HDA 規格書提供 `Cold Start ≤ 120 s`（#10）與 `Reacquisition ≤ 5 s (30-sec outage)`（#11）。由於 Starship 再入 70–40 km 電漿黑障通常持續 5–10 分鐘（遠超 30 秒短暫斷訊），建議 C137 在黑障結束後的失鎖重捕獲情境中，以 `120 s`（冷啟動上限）作為無輔助最壞情境，並視 INS 輔助狀態於 `5–120 s` 之間建模。
4. **若監督端要求「民規且明文標示 1σ／2σ」之備選單一文件**：
   - 本交付檔主表嚴格維持**單一文件**（L3Harris TruTrak-M HDA），不混用他廠數據。若審查時監督端傾向改採**非軍規（無 M-Code）且規格書明文印有 `2σ` 或 `1σ`** 之單一文件，可參考 `search_log` 第 13 項之 **SkyFox Labs piNAV-NG Flight Model**（Rev. F, 2018：`1 Hz`、`10 m (2σ)` 水平、`10 cm/s (2σ)`、`90 s` 冷啟動、`0–9 km/s`、`0–3,600 km`、`0–5 g`），但其僅為單頻 L1、1 Hz 之立方衛星級接收機，動態餘裕與更新率遠不如 TruTrak-M HDA，故本報告仍推薦以 TruTrak-M HDA 作為運載火箭級首選類比。

## 審查回覆
（尚未退回，暫無需填寫。）
