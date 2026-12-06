# G-02：C130 發射時刻、計畫時間軸、Flight 11 軌道根數與 ascent.yaml perigee 來源查證

派工日期：2026-12-05　完成日期：2026-12-06

## 摘要
共 12 筆，找到一手 7 筆，非正規 5 筆，類比 0 筆，推導 0 筆，找不到 0 筆。（註：第 7、8 筆之 `-6000 m` 與 `4000 m` 係由非正規來源 JSR #850 之 `(-1 ± 5) km` 上下界算出，依從嚴原則標為【非正規】並於推導說明段附算式；第 9–12 筆為 SpaceX 官方頁面時間軸，已逐筆核對並顯著標明為**計畫值**，非遙測量測值。）

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/entry.yaml:space_weather.flight10.launch_utc_seconds_of_day` | Block 2（B16 / S37，Flight 10） | 84600（2025-08-26 23:30 UTC，±30 s） | s | 一手 | primary | *Starship's Tenth Flight Test*，SpaceX，2025-08-26，https://www.spacex.com/launches/starship-flight-10 | 內文第 1 段（2025-08-26 屬 CDT = UTC−5，6:30 p.m. CT = 23:30 UTC） | "Starship's tenth flight test lifted off on August 26, 2025, at 6:30 p.m. CT from Starbase, Texas, taking a significant step forward in developing the world's first fully reusable launch vehicle." | 2026-12-06 |
| 2 | `data/entry.yaml:space_weather.flight11.launch_utc_seconds_of_day` | Block 2（B15-2 / S38，Flight 11） | 84180（2025-10-13 23:23 UTC，±30 s） | s | 一手 | primary | *Starship's Eleventh Flight Test*，SpaceX，2025-10-13，https://www.spacex.com/launches/starship-flight-11 | 內文第 1 段（2025-10-13 屬 CDT = UTC−5，6:23 p.m. CT = 23:23 UTC） | "On Monday, October 13, 2025, at 6:23 p.m. CT, Starship lifted off from Starbase, Texas on its eleventh flight test." | 2026-12-06 |
| 3 | `data/entry.yaml:space_weather.flight13.launch_utc_seconds_of_day` | V3（B20 / S40，Flight 13） | 82260（2026-07-24 22:51 UTC，±30 s） | s | 一手 | primary | *Starship's Thirteenth Flight Test*，SpaceX，2026-07-24，https://www.spacex.com/launches/starship-flight-13 （輔證發射窗：FAA ATCSCC Advisory 116，2026-07-23，https://www.fly.faa.gov/adv/adv_otherdis?adv_date=07232026&advn=116） | 內文第 1 段（2026-07-24 屬 CDT = UTC−5，5:51 p.m. CT = 22:51 UTC；FAA 公告窗口 2245Z–0056Z） | "On Friday, July 24, 2026, at 5:51 p.m. CT, Starship lifted off from Starbase, Texas on its thirteenth flight test." | 2026-12-06 |
| 4 | `data/entry.yaml:space_weather.flight15.launch_utc_seconds_of_day` | V3（B22 / S42，Flight 15） | 82056（2026-11-13 22:47:36 UTC） | s | 【非正規】 | unofficial | *GCAT Launch Log (`launchlog.tsv`)*，Jonathan McDowell（轉引 `nasaspaceflight.com`），更新 2026-12-06，https://planet4589.org/space/gcat/tsv/derived/launchlog.tsv （同見 *Jonathan's Space Report No. 862*，2026-12-01，https://planet4589.org/space/jsr/back/news.862.txt ；發射日期 2026-11-13 獲一手證實：SpaceX Flight 15 頁 https://www.spacex.com/launches/starship-flight-15 與 CelesTrak *Recently Decayed Objects* https://celestrak.org/satcat/decayed-with-last.php?FORMAT=json-pretty） | `launchlog.tsv` 條目 `2026-256AC`（JSR #862 第 200 行 `Nov 13 2247`；CelesTrak 表列 `2026-256AC` / NORAD `101384`） | "2026-256  2026 Nov 13 2247:36  2026-256AC  P  Starship FT-15  Starship 42  S101384 ... Starship V3  B22/S42 ... nasaspaceflight.com"；CelesTrak："2026-256AC 101384 STARSHIP-15 US 2026-11-13 STARB 2026-11-14 2026-11-14T20:24:00" | 2026-12-06 |
| 5 | `data/vehicle.yaml:flights.flight11.orbit.apogee_altitude` | Block 2（B15-2 / S38，Flight 11） | 192000（192 km） | m | 【非正規】 | unofficial | *Jonathan's Space Report No. 850*，Jonathan McDowell，2025-10-18，https://planet4589.org/space/jsr/back/news.850.txt （輔證：*GCAT Auxiliary Catalog `auxcat.tsv`*，https://planet4589.org/space/gcat/tsv/cat/auxcat.tsv ；CelesTrak／USSPACECOM SATCAT 查無編目） | 第 44–45 行（正文）及第 278 行（Table of Recent Orbital and near-Orbital Launches，`U04`）；`auxcat.tsv` 條目 `A11645`（`NSO`、`OQUAL=J`） | "Ship completed a successful burn to an orbit of ( -1 plus or minus 5 ) x 192 km x 26 deg." / "Oct 13 2323   Starship 38   Starship   Starbase OLP1   Test   U04  -1 x 192 x 26.5?" | 2026-12-06 |
| 6 | `data/vehicle.yaml:flights.flight11.orbit.inclination` | Block 2（B15-2 / S38，Flight 11） | 26.5（JSR #850 表列 `26.5?`；正文 `26`；GCAT `26.40`） | deg | 【非正規】 | unofficial | *Jonathan's Space Report No. 850*，Jonathan McDowell，2025-10-18，https://planet4589.org/space/jsr/back/news.850.txt （輔證：*GCAT Auxiliary Catalog `auxcat.tsv`*，https://planet4589.org/space/gcat/tsv/cat/auxcat.tsv ；CelesTrak／USSPACECOM SATCAT 查無編目） | 第 45 行（`26 deg`）、第 278 行（`26.5?`）；`auxcat.tsv` 條目 `A11645`（`26.40`、`OQUAL=J`） | "Ship completed a successful burn to an orbit of ( -1 plus or minus 5 ) x 192 km x 26 deg." / "Oct 13 2323   Starship 38   Starship   Starbase OLP1   Test   U04  -1 x 192 x 26.5?" | 2026-12-06 |
| 7 | `data/ascent.yaml:target.perigee_min` | Block 2（B15-2 / S38，Flight 11） | -6000（−6 km，非計畫值，係獨立飛後估計下界） | m | 【非正規】 | unofficial | *Jonathan's Space Report No. 850*，Jonathan McDowell，2025-10-18，https://planet4589.org/space/jsr/back/news.850.txt （SpaceX 官方頁與 CelesTrak／USSPACECOM 均未公布近地點數值） | 第 44–45 行（由 `-1 plus or minus 5` 算得下界 `-1 - 5 = -6 km`） | "Ship completed a successful burn to an orbit of ( -1 plus or minus 5 ) x 192 km x 26 deg." | 2026-12-06 |
| 8 | `data/ascent.yaml:target.perigee_max` | Block 2（B15-2 / S38，Flight 11） | 4000（+4 km，非計畫值，係獨立飛後估計上界） | m | 【非正規】 | unofficial | *Jonathan's Space Report No. 850*，Jonathan McDowell，2025-10-18，https://planet4589.org/space/jsr/back/news.850.txt （SpaceX 官方頁與 CelesTrak／USSPACECOM 均未公布近地點數值） | 第 44–45 行（由 `-1 plus or minus 5` 算得上界 `-1 + 5 = +4 km`） | "Ship completed a successful burn to an orbit of ( -1 plus or minus 5 ) x 192 km x 26 deg." | 2026-12-06 |
| 9 | `data/vehicle.yaml:flights.flight11.events.*`（共 17 項事件，**計畫值**） | Block 2（B15-2 / S38，Flight 11） | 62–3985（max_q 62、meco 157、hot_staging 159、boostback_start 169、boostback_end 218、hot_stage_jettison 220、booster_landing_burn_start 380、booster_landing_burn_end 396、seco 538、raptor_relight 2269、entry 2863、transonic 3810、subsonic 3832、ship_landing_burn_start 3958、ship_flip 3960、ship_burn_3_to_2 3969、splashdown 3985；**均為計畫值**） | s | 一手 | primary | *Starship's Eleventh Flight Test*，SpaceX，2025-10-13，https://www.spacex.com/launches/starship-flight-11 | `FLIGHT TEST TIMELINE` 表（表頭明註 `All Times Approximate`） | "FLIGHT TEST TIMELINE / All Times Approximate / 00:01:02 Max Q ... 00:08:58 Starship engine cutoff ... 01:06:25 An exciting landing!" | 2026-12-06 |
| 10 | `data/vehicle.yaml:flights.flight12.events.*`（共 9 項事件，**計畫值**） | V3（Flight 12） | 45–3908（max_q 45、meco 142、hot_staging 144、seco 491、entry 2867、transonic 3749、subsonic 3788、ship_landing_burn_start 3906、ship_flip 3908；**均為計畫值**） | s | 一手 | primary | *Starship's Twelfth Flight Test*，SpaceX，2026-05-22，https://www.spacex.com/launches/starship-flight-12 | `FLIGHT TEST TIMELINE` 表（表頭明註 `All Times Approximate`） | "FLIGHT TEST TIMELINE / All Times Approximate / 00:00:45 Max Q ... 00:08:11 Starship engine cutoff ... 01:05:08 Landing flip" | 2026-12-06 |
| 11 | `data/vehicle.yaml:flights.flight13.events.*`（共 9 項事件，**計畫值**） | V3（B20 / S40，Flight 13） | 58–3903（max_q 58、meco 138、hot_staging 141、seco 485、entry 2850、transonic 3743、subsonic 3781、ship_landing_burn_start 3901、ship_flip 3903；**均為計畫值**） | s | 一手 | primary | *Starship's Thirteenth Flight Test*，SpaceX，2026-07-24，https://www.spacex.com/launches/starship-flight-13 | `FLIGHT TEST TIMELINE` 表（表頭明註 `All Times Approximate`） | "FLIGHT TEST TIMELINE / All Times Approximate / 00:00:58 Max Q ... 00:08:05 Starship engine cutoff ... 01:05:03 Landing flip" | 2026-12-06 |
| 12 | `data/vehicle.yaml:flights.flight15.events.*`（共 13 項事件）與 `data/entry.yaml:interface_states.flight15_spacex_entry_event`（**計畫值**） | V3（B22 / S42，Flight 15） | 58–81154（max_q 58、meco 139、hot_staging 141、seco 489、deorbit_burn_start 77757、entry 79846、transonic 80974、subsonic 81013、ship_landing_burn_start 81136、ship_flip 81138、ship_burn_3_to_2 81146、ship_burn_2_to_1 81153、ship_catch 81154；**均為計畫值**） | s | 一手 | primary | *Starship Flight 15*，SpaceX，2026-11-14，https://www.spacex.com/launches/starship-flight-15 | `FLIGHT TIMELINE` 表（表頭明註 `All Times Approximate`；表中仍列 `00:06:35 Super Heavy landing burn shutdown and catch`，但實際助推器中止返場並於海上自毀，足證整張表屬飛前計畫值） | "FLIGHT TIMELINE / All Times Approximate / 00:00:58 Max Q ... 00:06:35 Super Heavy landing burn shutdown and catch ... 22:10:46 Starship entry ... 22:32:34 Starship landing burn shutdown and catch" | 2026-12-06 |

## search_log

### #4：`data/entry.yaml:space_weather.flight15.launch_utc_seconds_of_day`（Flight 15 精確 UTC 時刻 `22:47:36 UTC`，標為【非正規】）
- **查過的來源**：
  1. SpaceX 官方任務頁（`https://www.spacex.com/launches/starship-flight-15`）：正文僅寫 `"On Friday, November 13, Starship lifted off from Starbase, Texas on its 15th flight."`，未刊載發射鐘面時刻（僅確認日期 `2026-11-13`）。
  2. CelesTrak *Recently Decayed Objects*（`https://celestrak.org/satcat/decayed-with-last.php?FORMAT=json-pretty`，檢索 `2026-256AC` / NORAD `101384`）：確認 USSPACECOM SATCAT 收錄 `STARSHIP-15`（`2026-256AC`、發射日期 `2026-11-13`、發射場 `STARB`、墜毀／著陸日期 `2026-11-14`、末筆軌道歷元 `2026-11-14T20:24:00`），但 SATCAT 欄位僅記錄發射日期，無發射時分秒；另因本機直連 `celestrak.org` API 逾時，無法直接下載首筆歷史 GP 歷元。
  3. FAA 空域公告與 TFR（搜尋關鍵字 `"6/7129" OR "6/7130" OR "6/7165" "Starship" FAA TFR`、`site:fly.faa.gov "STARSHIP" "FLT 15" OR "FLIGHT 15"`）：FAA TFR `FDC 6/7129` 僅界定計畫發射空域管制窗口（2026-11-13 22:30 UTC 至 2026-11-14 00:40 UTC），不含實際離地秒數。
  4. SpaceX 官方 X 帳號（搜尋關鍵字 `site:x.com/SpaceX "Starship" "Flight 15" OR "liftoff" "November 13, 2026"`）：X 貼文受登入與搜尋索引限制，未直接取得原始官方推文頁面；第三方彙整（SpaceNexus）記錄 `@SpaceX` 於 `22:48 UTC` 發布起飛推文。
  5. Jonathan McDowell GCAT `launchlog.tsv`（`https://planet4589.org/space/gcat/tsv/derived/launchlog.tsv`）與 *Jonathan's Space Report No. 862*（`https://planet4589.org/space/jsr/back/news.862.txt`）：`launchlog.tsv` 記錄 `2026 Nov 13 2247:36`（`82056 s`），但來源欄註明為 `nasaspaceflight.com`（非 SpaceX／FAA／USSPACECOM 一手）。
- **結論**：發射日期 `2026-11-13` 具一手來源（SpaceX + CelesTrak SATCAT），但精確時刻 `22:47:36 UTC`（`82056 s`）在公開文本中僅有非官方來源（GCAT 轉引 NASASpaceflight、Launch Library 2、媒體報導 `4:47 p.m. CT`），故依規則降級為【非正規】（`unofficial`）。

### #5、#6：`data/vehicle.yaml:flights.flight11.orbit.apogee_altitude`（192 km）與 `inclination`（26.5°）（標為【非正規】）
- **查過的來源**：
  1. *Jonathan's Space Report No. 850*（`https://planet4589.org/space/jsr/back/news.850.txt`，2025-10-18）：直讀原文第 43–49 行與第 278 行。正文記載 `(-1 plus or minus 5) x 192 km x 26 deg`，表列記載 `U04  -1 x 192 x 26.5?`（傾角附問號 `?`）。
  2. GCAT *Satellite Catalog* `satcat.tsv`（反映 USSPACECOM／CelesTrak 正式編目，`https://planet4589.org/space/gcat/tsv/cat/satcat.tsv`）與 *Auxiliary Catalog* `auxcat.tsv`（`https://planet4589.org/space/gcat/tsv/cat/auxcat.tsv`）：`satcat.tsv` 在 `2025 Oct 13` 僅收錄中國 `Shiyan 31`（`2025-227A/B`），**完全沒有 Starship Flight 11（Ship 38）**；Ship 38 僅列於非正式輔助目錄 `auxcat.tsv`（編號 `A11645`、國際編號欄為 Jonathan 自編 `2025-U04`、SATCAT 欄標 `NSO`＝非美軍編目次軌道、軌道品質旗標 `OQUAL=J`＝Jonathan 獨立估計，數值 `-1? x 192 km x 26.40 deg`）。
  3. CelesTrak 網站搜尋（`site:celestrak.org "2025-10-13" OR "STARB" OR "STARSHIP"`）：確認 CelesTrak／USSPACECOM 未對次軌道 Flight 11 編目亦無 TLE／GP 軌道根數（對照：入軌的 Flight 15 已以 `2026-256AC` / NORAD `101384` 收錄於 CelesTrak）。JSR #849 第 44–47 行亦明言同類次軌道飛試 `"will not be cataloged by Space Force or given an international designation"`。
  4. SpaceX 官方 Flight 11 頁（`https://www.spacex.com/launches/starship-flight-11`）：僅稱 `"achieved its planned velocity and trajectory"`，未公布遠地點或傾角數值。
- **結論**：Flight 11 遠地點與傾角均無 SpaceX／FAA／USSPACECOM 一手來源，完全出自 Jonathan McDowell 獨立估算（JSR #850 與 GCAT `auxcat.tsv`），應降級為【非正規】（`unofficial`），不可維持 `sourced`。

### #7、#8：`data/ascent.yaml:target.perigee_min`（-6000 m）與 `target.perigee_max`（4000 m）（標為【非正規】）
- **查過的來源**：
  1. 追查 `data/ascent.yaml` 原引 Wikipedia `S5`（`Initial: −6 to 4 km`）之出處：Wikipedia 腳註 `[1]` 指向 *Jonathan's Space Report No. 850*（`https://planet4589.org/space/jsr/back/news.850.txt`）。直讀 JSR #850 第 44–45 行，原文為 `"( -1 plus or minus 5 ) x 192 km x 26 deg"`，即 `-1 - 5 = -6 km`、`-1 + 5 = +4 km`。
  2. SpaceX 官方 Flight 11 頁（`https://www.spacex.com/launches/starship-flight-11`）：無任何近地點高度數值。
  3. 網頁搜尋（`"Starship" "Flight 11" perigee "-6" OR "-6 km" OR "4 km" -wikipedia`、`"Flight 11" "perigee" "-1" "5" "192" "McDowell" OR "JSR" OR "Starship"`）：除轉述 Wikipedia 或 JSR #850 外，無任何 SpaceX、FAA 或 USSPACECOM／CelesTrak 官方文件公布 Flight 11 近地點範圍。
  4. CelesTrak／USSPACECOM SATCAT（透過 GCAT `satcat.tsv` 與 CelesTrak 檢索）：Flight 11 屬次軌道未編目（`NSO`），無官方軌道根數。
- **結論**：`perigee_min` 與 `perigee_max` 並無一手來源，實質出自 JSR #850 之獨立估計不確定區間 `(-1 ± 5) km`，應降級為【非正規】（`unofficial`）。

## 推導與類比說明
- 本交付檔無獨立【推導】或【類比】項目。
- 補充說明第 7、8 筆（`data/ascent.yaml:target.perigee_min`、 `target.perigee_max`）之數值轉換關係：
  - 依 JSR #850（第 45 行）所載獨立估計近地點 $h_p = -1 \pm 5\ \text{km}$：
    - `perigee_min` $= (-1 - 5)\ \text{km} = -6\ \text{km} = -6000\ \text{m}$
    - `perigee_max` $= (-1 + 5)\ \text{km} = +4\ \text{km} = 4000\ \text{m}$
  - 因輸入值本身屬【非正規】（Jonathan McDowell 獨立估算，非官方來源），故此二筆維持標註【非正規】。

## 給製作端的建議
1. **`data/entry.yaml` Flight 10、11、13 的 `launch_utc_seconds_of_day` 可立即升級為 `sourced`（一手）**：
   - 現有 `data/entry.yaml` 的 `search_log` 寫「SpaceX flight pages give the date only」，經 2026-12-06 實測查證**與事實不符**：SpaceX 官方任務頁 `starship-flight-10`（6:30 p.m. CT = 23:30 UTC）、`starship-flight-11`（6:23 p.m. CT = 23:23 UTC）、`starship-flight-13`（5:51 p.m. CT = 22:51 UTC）首段均明載起飛分鐘。
   - 建議將此三筆的 `sources` 由 `WIKI_F10`／`WIKI_F11`／`WIKI_F13` 改為對應 SpaceX 官方任務頁（`primary`），`status` 改為 `sourced`，並註記精確度為 `±30 s`（分鐘級）。經核對，±30 s（乃至與 GCAT 秒級時間之差 3–45 s）均遠小於各航次再入時刻距 UTC 午夜之安全餘裕（F10 距午夜 11.5 min、F11 距午夜 4.3 min、F13 距午夜 27 min），**太空天氣日期與 `f107`／`f107a`／`ap` 數值完全不變**，且其相依旗標可隨之解除。
2. **`data/entry.yaml` Flight 15 的 `launch_utc_seconds_of_day`（`82056 s`）應維持 `unofficial`，但可改引 GCAT `launchlog.tsv`（取代 Wikipedia `WIKI_F15`）**：
   - SpaceX Flight 15 官方頁確實僅載日期 `November 13`，未載鐘面時刻；CelesTrak SATCAT（`2026-256AC` / NORAD `101384`）亦僅載發射日期 `2026-11-13`。
   - 建議將來源由 `WIKI_F15` 改為 GCAT `launchlog.tsv`（註明轉引 `nasaspaceflight.com`）並維持 `status: unofficial`；若製作端日後以 `yt-dlp`／X API 取得 `F15_WEBCAST`（`https://x.com/i/broadcasts/2brajgZlOKRMka`）之開播 UTC 時間戳加上直播內 `T-0` 偏移量，或由 Space-Track 下載 `2026-256AC` 首筆 GP 歷元反推，即可再升級為 `sourced`。又 Flight 15 再入時刻約 `2026-11-14 20:49 UTC`，距午夜逾 3 小時，太空天氣日期對分鐘級誤差完全不敏感。
3. **`data/vehicle.yaml:flights.flight11.orbit.apogee_altitude` 與 `inclination` 必須降級為 `unofficial`，並修正來源與傾角註記**：
   - `data/reports/secondary_only.json` 將此二筆列為只靠二手／未讀來源；實讀 JSR #850 與比對 CelesTrak／GCAT 後確認：Flight 11 未被 USSPACECOM／CelesTrak 編目（`NSO`、`2025-U04`），JSR #850 係 Jonathan McDowell 獨立估算，並非 `primary`。
   - 建議將 `S5b` 的 `kind` 由 `primary_cited_not_yet_read` 改為 `unofficial`（移除 `S5` Wikipedia 引用），將 `apogee_altitude` 與 `inclination` 的 `status` 由 `sourced` 降級為 `unofficial`，並在 `inclination` 註記 JSR #850 正文寫 `26 deg`、表列寫 `26.5?`（帶問號）、GCAT `auxcat.tsv` 寫 `26.40 deg`（`OQUAL=J`）。
4. **`data/ascent.yaml:target.perigee_min` 與 `target.perigee_max` 必須降級為 `unofficial`，並更正「planned」文字誤植**：
   - `ascent.yaml` 目前將 `-6000 m` 與 `4000 m` 標為 `status: sourced`（僅引 Wikipedia `S5`）並寫為 `"Flight 11 planned initial perigee range"`。實查 JSR #850 第 45 行證明該數值是 Jonathan McDowell 對飛後軌道的**獨立估計不確定區間** `(-1 ± 5) km`，既非 SpaceX 一手資料，亦非「計畫範圍（planned range）」。
   - 建議移除 `S5`（Wikipedia），改引 JSR #850（`kind: unofficial`），將 `perigee_min`、`perigee_max` 降級為 `status: unofficial`（或由規格端依 A5 裁定改為具明確依據之測試邊界條件），並將註記中的 `planned initial perigee range` 修正為 `JSR #850 independent post-flight estimate (-1 ± 5 km)`。
5. **計畫時間軸標記（`data/vehicle.yaml:flights.flight11/12/13/15.events.*`）**：
   - SpaceX 四個官方任務頁的時間軸表頭均明載 `All Times Approximate`，且 Flight 15 頁面在助推器實際中止捕捉後仍保留 `00:06:35 Super Heavy landing burn shutdown and catch`，明確證實這些數值皆為**飛前計畫值（planned timeline）**而非飛後遙測量測值。
   - 建議在 `data/vehicle.yaml` 各航次 `events` 項目或區段加上結構化欄位（例如 `planned: true` 或 `timeline_kind: planned_approximate`），並移除 `flight11.events.*` 中多餘的 `S5`（Wikipedia）引用（`S5a` SpaceX 官方頁已完整涵蓋全部 17 個事件）。

## 審查回覆
（初次交付，尚無退回紀錄。）
