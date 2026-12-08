# G-01：C97 載具總體數據與 Raptor 最低節流一手來源稽核

派工日期：2026-12-05　完成日期：2026-12-07

## 摘要

共 23 筆（涵蓋 `data/vehicle.yaml` 全部原 `status: unofficial` 條目，含 Raptor 最低節流 40% 與 Starbase 座標），找到一手 4 筆（含 #17–#18 `@SpaceX` 官方貼文 2 筆，及 #1–#2 2020 年歷史值 2 筆已由 G-03 取代、不寫入 `launch_site`），非正規 3 筆（含 #13 範圍外 V4、不寫入 `vehicle.yaml`），類比 2 筆（來源等級維持 `unofficial`），推導 1 筆（輸入皆為 `primary`），找不到 13 筆。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/vehicle.yaml` `launch_site.starbase_latitude` | 2020 年 Boca Chica 發射場（早於 OLP-A，不寫入 launch_site） | `25.9971` | `deg` | 一手（歷史值，已由 G-03 取代） | primary | *Starship Users Guide*, Revision 1.0，Space Exploration Technologies Corp. (SpaceX)，2020-03，原始網址 `https://www.spacex.com/media/starship_users_guide_v1.pdf`（原網址已下架，僅由第三方全文鏡像 `https://laacz.lv/f/txt/starship_users_guide_v1.pdf` 讀到；另見 ESA eoPortal `https://www.eoportal.org/other-space-activities/starship-of-spacex` 轉述）。註：早於 2021 年起建之 OLP-A（Pad 1），與 G-03 之 FAA OE/AAA Tower 1 座標（`25.996097, -97.154706`）相差約 130 m（北約 110 m、西約 70 m）；**不寫入 `launch_site`，發射台座標以已整合入 `main` 之 G-03 為準** | p. 4（PDF p. 5），§PAYLOAD INTEGRATION | `"Boca Chica launch pad \| 25.9971° N latitude, 97.1554° W longitude"` | 2026-12-06 |
| 2 | `data/vehicle.yaml` `launch_site.starbase_longitude` | 2020 年 Boca Chica 發射場（早於 OLP-A，不寫入 launch_site） | `-97.1554` | `deg` | 一手（歷史值，已由 G-03 取代） | primary | *Starship Users Guide*, Revision 1.0，Space Exploration Technologies Corp. (SpaceX)，2020-03，原始網址 `https://www.spacex.com/media/starship_users_guide_v1.pdf`（原網址已下架，僅由第三方全文鏡像 `https://laacz.lv/f/txt/starship_users_guide_v1.pdf` 讀到；ESA eoPortal 轉述）。註：早於 OLP-A，與 G-03 之 FAA OE/AAA Tower 1 座標（`25.996097, -97.154706`）相差約 130 m（北約 110 m、西約 70 m）；**不寫入 `launch_site`，發射台座標以已整合入 `main` 之 G-03 為準** | p. 4（PDF p. 5），§PAYLOAD INTEGRATION | `"Boca Chica launch pad \| 25.9971° N latitude, 97.1554° W longitude"` | 2026-12-06 |
| 3 | `data/vehicle.yaml` `super_heavy.height_block2` | Block 2（V2）Super Heavy | —（repo 現值 `71.0`） | `m` | 【找不到】 | — | —（查無針對 Block 2 之現行一手來源；FAA 2025/04 Tiered EA `https://www.faa.gov/media/94346` Table 2 僅列 2022 PEA 包絡 71 m，SpaceX 現行頁僅列 V3 72 m） | — | — | 2026-12-06 |
| 4 | `data/vehicle.yaml` `super_heavy.dry_mass_block2` | Block 2（V2）Super Heavy | —（repo 現值 `275000.0`） | `kg` | 【找不到】 | — | —（SpaceX 官網／Updates、FAA 四份環評、NASA/NTRS 與 DLR 論文均無助推器乾重） | — | — | 2026-12-06 |
| 5 | `data/vehicle.yaml` `super_heavy.lox_mass_block3` | V3（Block 3）Super Heavy | —（repo 現值 `2860000.0`） | `kg` | 【找不到】 | — | —（SpaceX 官網 `https://www.spacex.com/vehicles/starship` 僅列 V3 Super Heavy 總推進劑 `3,650 t / 8 Mlb`，未拆分 LOX／CH4） | — | — | 2026-12-06 |
| 6 | `data/vehicle.yaml` `super_heavy.ch4_mass_block3` | V3（Block 3）Super Heavy | —（repo 現值 `790000.0`） | `kg` | 【找不到】 | — | —（同 #5，SpaceX 官網僅列總量 `3,650 t`，未公開 CH4 分量） | — | — | 2026-12-06 |
| 7 | `data/vehicle.yaml` `super_heavy.hot_staging_engines_running` | V3（Block 3）Super Heavy（註：Block 2 Flight 7 實測為 3 顆） | —（repo 現值 `5`） | `1` | 【找不到】 | — | —（SpaceX Updates 2026-05-12、Flight 12–15 頁面與 FAA 文件均無文字寫明熱分離留火引擎數） | — | — | 2026-12-06 |
| 8 | `data/vehicle.yaml` `super_heavy.grid_fins_with_catch_hardpoints` | V3（Block 3）Super Heavy | —（repo 現值 `2`） | `1` | 【找不到】 | — | —（SpaceX Updates 2026-05-12 僅寫 `"These fins include a new catch point"`，未寫明 3 片中幾片具捕捉硬點） | — | — | 2026-12-06 |
| 9 | `data/vehicle.yaml` `ship.height_block2` | Block 2（V2）Ship | `52.1` | `m` | 【非正規】 | unofficial | *IFT11: Starship 2.0's final flight*，Cité de l'espace（法國圖盧茲太空城科普新聞），2025-10-01，`https://en.cite-espace.com/space-news/ift11-starship-2-0s-final-flight/` | Starship V2's final flight 段 | `"The first-generation Starship was 50.3 m. Version 2 is 52.1 m. Starship V3 will keep the same dimensions, but its Super Heavy Booster will be slightly larger."` | 2026-12-06 |
| 10 | `data/vehicle.yaml` `ship.propellant_mass` | Block 2（V2）Ship（首飛於 Flight 7） | `1500000.0` | `kg` | 【推導】 | primary | 基準值（V1 `1,200 t`）：*Starship* 官方載具頁，Space Exploration Technologies Corp. (SpaceX)，Wayback 存檔 2024-09-28，`https://web.archive.org/web/20240928123235/https://www.spacex.com/vehicles/starship/`；增幅（Flight 7／Block 2 `+25%` 推進劑容積）：*Starship's Seventh Flight Test* 發射前官方任務頁 CMS JSON，SpaceX，Wayback 存檔 2025-01-15，`https://web.archive.org/web/20250115081354/https://content.spacex.com/api/spacex-website/missions/starship-flight-7`（另獲 Block 2 時期官網頁 Wayback 存檔 2025-05-30 `https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/` 直列 `1,500 t` 獨立印證） | 2024-09-28 官網 `STARSHIP` 表；2025-01-15 Flight 7 `paragraphs[3]`（`id: 2701`）；2025-05-30 官網 `STARSHIP` 表 | V1 基準：`"PROPELLANT CAPACITY 1,200 t / 2.6 Mlb"`；Flight 7 增幅：`"Redesigns to the propulsion system, including a 25 percent increase in propellant volume..."`（2025-05-30 官網印證：`"HEIGHT 52 m / 171 ft \| ... \| PROPELLANT CAPACITY 1,500 t / 3.3 Mlb"`） | 2026-12-07 |
| 11 | `data/vehicle.yaml` `ship.lox_mass` | Block 2（V2）Ship | —（repo 現值 `1170000.0`） | `kg` | 【找不到】 | — | —（SpaceX 官網與四份 FAA 環評皆未公開 Block 2 Ship 之 LOX／CH4 分拆質量） | — | — | 2026-12-06 |
| 12 | `data/vehicle.yaml` `ship.ch4_mass` | Block 2（V2）Ship | —（repo 現值 `330000.0`） | `kg` | 【找不到】 | — | —（同 #11，查無 Block 2 Ship 之 CH4 分量一手來源） | — | — | 2026-12-06 |
| 13 | `data/vehicle.yaml` `ship.rvac_engine_count_block4` | 範圍外（V4），不寫入 vehicle.yaml | `6` | `1` | 【非正規】 | unofficial | *Elon Musk says SpaceX's Starship, already the largest rocket on Earth, will get even bigger with next-gen V4 model*（轉引 Elon Musk 2026-11-15 個人 X 貼文 `https://x.com/elonmusk/status/2122141019894383027`），Space.com（航太新聞媒體），2026-11-16，`https://www.space.com/space-exploration/launches-spacecraft/elon-musk-says-spacexs-starship-already-the-largest-rocket-on-earth-will-get-even-bigger-with-next-gen-v4-model` | 正文第 4 段（引述 2026-11-15 貼文） | `"Engine count will be raised to 9, with 3 more Raptor-Vacuum engines added, and these will be higher-thrust V4 engines."` | 2026-12-06 |
| 14 | `data/vehicle.yaml` `raptor.family.length` | Raptor 1 / Raptor 2（早期構型；現行 Raptor 3 一手值為 `2.9 m`） | `3.1` | `m` | 【非正規】 | unofficial | *SpaceX's Starship - SN24, BN7*，Wevolver（工程規格彙整網站，轉錄早期 `spacex.com/vehicles/starship` Raptor V2 規格表），無發布日期，`https://www.wevolver.com/specs/spacexs-starship-sn24-bn7` | Technical Specifications 表，ENGINE - RAPTOR V2 列 | `"ENGINE - RAPTOR V2 \| Diameter: 1.3 m / 4 ft \| Height: 3.1 m / 10.2 ft"` | 2026-12-06 |
| 15 | `data/vehicle.yaml` `raptor.raptor3.throttle_min_fraction` | Raptor 3（以 Raptor 2 與 Raptor 1 節流下限類比；Raptor 3 的室壓與渦輪泵改動對節流下限的影響未知） | `0.4` | `1` | 【類比】 | unofficial | 參考系統 Raptor 2：*SpaceX Starship booster survives record-breaking 31-engine static fire*，Teslarati（航太新聞），2023-02-09，`https://www.teslarati.com/spacex-starship-booster-survives-most-powerful-static-fire-in-history/`；參考系統 Raptor 1：Elon Musk 個人 X 貼文，2020-08-17，`https://x.com/elonmusk/status/1295553672454311941`（逐字轉錄見 HobbySpace，2020-08-21，`https://hobbyspace.com/Blog/?p=22569`） | Teslarati 正文 Incinerating rocket records 段；Musk 2020-08-17 貼文（HobbySpace 2020-08-21 摘錄） | Raptor 2（Teslarati）：`"Raptor is theoretically designed to throttle as low as 40%, or 92 tons (~200,000 lbf) of thrust."`；Raptor 1（Musk）：`"Max demonstrated Raptor thrust is ~225 tons & min is ~90 tons, so they're actually quite similar."` | 2026-12-06 |
| 16 | `data/vehicle.yaml` `raptor.raptor3.l0.throttle_min` | Raptor 3 L0 表下限（以 Raptor 2 與 Raptor 1 節流下限類比；Raptor 3 的室壓與渦輪泵改動對節流下限的影響未知） | `0.4` | `1` | 【類比】 | unofficial | 參考系統 Raptor 2：*SpaceX Starship booster survives record-breaking 31-engine static fire*，Teslarati（航太新聞），2023-02-09，`https://www.teslarati.com/spacex-starship-booster-survives-most-powerful-static-fire-in-history/`；參考系統 Raptor 1：Elon Musk 個人 X 貼文，2020-08-17，`https://x.com/elonmusk/status/1295553672454311941`（逐字轉錄見 HobbySpace，2020-08-21，`https://hobbyspace.com/Blog/?p=22569`） | Teslarati 正文 Incinerating rocket records 段；Musk 2020-08-17 貼文（HobbySpace 2020-08-21 摘錄） | Raptor 2（Teslarati）：`"Raptor is theoretically designed to throttle as low as 40%, or 92 tons (~200,000 lbf) of thrust."`；Raptor 1（Musk）：`"Max demonstrated Raptor thrust is ~225 tons & min is ~90 tons, so they're actually quite similar."` | 2026-12-06 |
| 17 | `data/vehicle.yaml` `raptor.raptor3_2024_target.thrust_sl` | Raptor 3（2024-08 目標設計，海平面版；非飛行版 250 tf） | `2.746e+6`（280 tf） | `N` | 一手 | primary | SpaceX 官方 X 帳號（`@SpaceX`）Raptor 3 規格貼文，Space Exploration Technologies Corp. (SpaceX)，2024-08-03，`https://x.com/SpaceX/status/1819772716339339664`（經 X 官方 Syndication 端點 `https://cdn.syndication.twimg.com/tweet-result?id=1819772716339339664&token=x` 與官方 oEmbed 端點 `https://publish.x.com/oembed?url=https://x.com/SpaceX/status/1819772716339339664` 直接讀取驗證） | `created_at: 2024-08-03T16:29:59.000Z` | `"Raptor 3 (sea level variant)\n\nThrust: 280tf\nSpecific impulse: 350s\nEngine mass: 1525kg\nEngine + vehicle-side commodities and hardware mass : 1720kg"` | 2026-12-07 |
| 18 | `data/vehicle.yaml` `raptor.raptor3_2024_target.isp_unlabelled` | Raptor 3（2024-08 目標設計；`350 s` 未標明海平面或真空，非飛行版 250 tf） | `350.0` | `s` | 一手 | primary | SpaceX 官方 X 帳號（`@SpaceX`）Raptor 3 規格貼文，Space Exploration Technologies Corp. (SpaceX)，2024-08-03，`https://x.com/SpaceX/status/1819772716339339664`（經 X 官方 Syndication 端點 `https://cdn.syndication.twimg.com/tweet-result?id=1819772716339339664&token=x` 與官方 oEmbed 端點 `https://publish.x.com/oembed?url=https://x.com/SpaceX/status/1819772716339339664` 直接讀取驗證；註：貼文雖標海平面構型，但 `Specific impulse: 350s` 未標明海平面或真空背壓） | `created_at: 2024-08-03T16:29:59.000Z` | `"Raptor 3 (sea level variant)\n\nThrust: 280tf\nSpecific impulse: 350s\nEngine mass: 1525kg\nEngine + vehicle-side commodities and hardware mass : 1720kg"` | 2026-12-07 |
| 19 | `data/vehicle.yaml` `flights.flight7.events.max_q` | Block 2（B14-1 / S33），Flight 7 | —（repo 現值 `62`） | `s` | 【找不到】 | — | —（SpaceX 現行 Flight 7 頁面 `https://www.spacex.com/launches/starship-flight-7` 無時間表；`00:01:02` 係發射前計畫表近似值，非實測遙測） | — | — | 2026-12-06 |
| 20 | `data/vehicle.yaml` `flights.flight7.events.hot_stage_jettison` | Block 2（B14-1 / S33），Flight 7 | —（repo 現值 `222`） | `s` | 【找不到】 | — | —（SpaceX 現行 Flight 7 頁面、2025-02-24 調查報告與 FAA 聲明皆無熱分離環拋離時間；C96 確認直播畫面未顯示） | — | — | 2026-12-06 |
| 21 | `data/vehicle.yaml` `flights.flight7.events.booster_transonic` | Block 2（B14-1 / S33），Flight 7 | —（repo 現值 `386`） | `s` | 【找不到】 | — | —（SpaceX 現行 Flight 7 頁面與 2025-02-24 調查報告皆無穿音速時間；`00:06:26` 係發射前計畫表近似值） | — | — | 2026-12-06 |
| 22 | `data/vehicle.yaml` `flights.flight7.events.ship_loss_of_telemetry` | Block 2（B14-1 / S33），Flight 7 | —（repo 現值 `506`） | `s` | 【找不到】 | — | —（SpaceX Flight 7 頁僅寫 `"after approximately eight and a half minutes of flight"`，2025-02-24 調查報告寫 `"just over eight minutes and 20 seconds into flight"`；精確 `506 s` 須補擷取已入庫之一手直播 `F7_WEBCAST` T+450–515 s） | — | — | 2026-12-06 |
| 23 | `data/vehicle.yaml` `flights.flight7.orbit.apogee_altitude` | Block 2（B14-1 / S33），Flight 7 | —（repo 現值 `1.46e+5`） | `m` | 【找不到】 | — | —（所有文字一手文件均無 `146 km`；該數值為 `F7_WEBCAST` T+08:26 斷訊瞬間疊字高度，須補擷取 T+450–515 s 方能升格一手） | — | — | 2026-12-06 |

---

## search_log

> **本次統一查核之核心一手文件（已實測開啟／檢索，2026-12-06）**：
> - **SpaceX Starship 官方頁**：`https://www.spacex.com/vehicles/starship`（已直接瀏覽；僅含現行 **V3** 規格：全高 124 m、Ship 52 m / 1,600 t / 1,614 tf、Super Heavy 72 m / 3,650 t / 8,240 tf、Raptor 1.3 m × 2.9 m / 250 tf）。
> - **SpaceX Updates**：`https://www.spacex.com/updates`（已直接瀏覽；並經鏡像 `https://laboffuture.com/live-updates/introducing-starship-v3` 核對 2026-05-12 *Introducing Starship V3* 全文，與 `spacex.com/updates` 搜尋摘錄逐字一致）。
> - **SpaceX 官方飛行頁**：`https://www.spacex.com/launches/starship-flight-7`、`...-12`、`...-13`、`...-14`、`...-15`（均已直接瀏覽）。
> - **SpaceX *Starship Users Guide* Rev. 1.0（2020-03）**：經全文鏡像 `https://laacz.lv/f/txt/starship_users_guide_v1.pdf` 直接瀏覽全部 6 頁。
> - **FAA 2025/04 Boca Chica Increased Cadence Final Tiered EA**（2025-04-24 簽署）：`https://www.faa.gov/media/94346`（已直接瀏覽至 p. 10 / PDF p. 18 Table 2）。
> - **FAA 2026/01 LC-39A Final EIS**（2026-01-29 發布）：`https://www.faa.gov/space/stakeholder_engagement/spacex_starship_ksc/SpaceX-SSH-LC-39A-Final-EIS-Volume-I.pdf` 與 Executive Summary `.../SpaceX-SSH-LC-39A-Final-EIS_Executive-Summary.pdf`（已直接瀏覽 Exec Summary + 檢索 Vol. I）。
> - **FAA 2026/02 Boca Chica Additional Launch Trajectories & Starship RTLS Final Tiered EA**（2026-02-12 簽署，`PEAX-012-12-000-1758121750`）：`https://www.faa.gov/space/stakeholder_engagement/spacex_starship/Final_Tiered_EA_Additional_Launch_Trajectories_Starship_RTLS_mission_profiles_SpaceX_Starship-Super_Heavy_Boca_Chica.pdf`（已直接瀏覽主文 pp. 1–18；§2.2 p. 4 明示僅評估空域關閉與 AHA，發射／著陸載具操作沿用 2022 PEA 與 2025/04 EA，無載具規格表）。
> - **連線限制說明**：2026-12-06 初版以 `google:browse` 開啟 `web.archive.org` 與 `x.com` 均受阻擋；2026-12-07 依監督審查 1 改以 `curl` 直接存取 X 官方公開端點（`publish.twitter.com/oembed` -> `publish.x.com/oembed` 與 `cdn.syndication.twimg.com/tweet-result`，成功讀取 #17、#18 `@SpaceX` 原文與 UTC 時間戳）及 `web.archive.org` 指定歷史快照（成功讀取 #10 SpaceX Flight 7 發射前 CMS JSON 與 2024-09／2025-05 `spacex.com/vehicles/starship/` 快照；該站對連續請求實施 HTTP 429 限流）。

### #3 `super_heavy.height_block2`（【找不到】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates、SpaceX Flight 7/12–15 頁面、SpaceX *Starship Users Guide*（2020）、FAA 2025/04 Tiered EA（`media/94346` Table 2 p. 10）、FAA 2026/01 LC-39A Final EIS（ES-8）、FAA 2026/02 RTLS Tiered EA（§2.2 p. 4）、Wayback Machine（2025 年 `spacex.com/vehicles/starship` 快照）。
- **關鍵字**：`site:spacex.com/vehicles/starship`；`"Starship" "Block 2" OR "Flight 7" "52.1" OR "52 m" "1,500" "71 m" SpaceX`；`site:faa.gov "Starship" "Super Heavy" "71" OR "52" "propellant" "metric tons"`；`site:web.archive.org/web/2025 "spacex.com/vehicles/starship"`。
- **結果**：SpaceX 現行頁僅列 V3 Super Heavy `72 m / 236 ft`；FAA 2025/04 EA Table 2 p. 10 列 `2022 PEA Super Heavy: 71 m` 與 `Upgraded Super Heavy: 80 m`，屬環評包絡非 Block 2 專屬規格；FAA 2026/01 LC-39A EIS 僅列全箭上限 `150 m`；FAA 2026/02 RTLS EA 無載具尺寸；Wayback Machine 無法開啟。故無可驗證之 Block 2 一手來源。

### #4 `super_heavy.dry_mass_block2`（【找不到】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates（含 2026-05-12 *Introducing Starship V3*）、SpaceX *Starship Users Guide*（2020）、SpaceX Flight 7/12–15 頁面、FAA 2025/04 Tiered EA、FAA 2026/01 LC-39A Final EIS、FAA 2026/02 RTLS Tiered EA、NASA NTRS、DLR 2025 論文（`elib.dlr.de/214509`、`221988`）。
- **關鍵字**：`"Super Heavy" "dry mass" "275" OR "200" OR "250" SpaceX OR FAA OR Elon Musk`；`"275" "empty mass" OR "dry mass" "Super Heavy" -wikipedia`；`"SpaceX" "Super Heavy" "275" "tonnes" OR "tons" "dry" OR "empty" "NASASpaceflight" OR "Space.com" OR "Ars Technica" OR "Everyday Astronaut"`。
- **結果**：SpaceX 官網與全部 FAA／NASA 官方文件均未公布任何版本 Super Heavy 之乾重；2026-05-12 *Introducing Starship V3* 僅提及 Raptor 3 系統每顆減重約 1 t。`275 t` 除維基百科與論壇轉述外查無原始一手出處。

### #5 `super_heavy.lox_mass_block3`（【找不到】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates、SpaceX Flight 12–15 頁面、SpaceX *Starship Users Guide*（2020）、FAA 2025/04 Tiered EA（Table 2 p. 10）、FAA 2026/01 LC-39A Final EIS（§2.1.2）、FAA 2026/02 RTLS Tiered EA。
- **關鍵字**：`"Starship V3" OR "Block 3" "2,860" OR "790" OR "1,170" OR "330" "LOX" OR "methane" OR "liquid oxygen"`；`"2,860" "790" "liquid oxygen" "liquid methane" "Super Heavy" -wikipedia`；`"1,170" "330" "2,860" "790" "Starship" "SpaceX"`。
- **結果**：SpaceX 官網（`S15`）僅公布 V3 Super Heavy 總推進劑容量 `3,650 t / 8 Mlb`，未拆分 LOX 與 CH4；FAA 文件亦僅列總量包絡（`3,700 / 4,100 MT`）。`-wikipedia` 檢索回傳 0 筆結果，確認 `2,860 t` 無任何一手來源（註：`3,650 × 3.6 / 4.6 = 2,856.5 t`）。

### #6 `super_heavy.ch4_mass_block3`（【找不到】）
- **查過的來源**：同 #5（SpaceX `S15`、Updates、Flight 12–15、*Starship Users Guide* 2020、FAA 2025/04 EA、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA）。
- **關鍵字**：`"2,860" "790" "liquid oxygen" "liquid methane" "Super Heavy" -wikipedia`；`site:spacex.com "starship" "propellant" "1,500" OR "1,600" OR "3,400" OR "3,650"`。
- **結果**：與 #5 相同，任何一手文件均未將 V3 Super Heavy `3,650 t` 拆分為 LOX／CH4；`-wikipedia` 檢索 0 筆，確認 `790 t` 無一手來源（註：`3,650 / 4.6 = 793.5 t`）。

### #7 `super_heavy.hot_staging_engines_running`（【找不到】）
- **查過的來源**：SpaceX Updates（2026-05-12 *Introducing Starship V3* 全文）、SpaceX Flight 7/12/13/14/15 官方頁面（已全數直接瀏覽）、SpaceX Starship 官網頁（`S15`）、FAA 2025/04 Tiered EA、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA。
- **關鍵字**：`"Super Heavy" "hot staging" "3 engines" OR "5 engines" SpaceX OR "Raptor"`；`"five inner engines" OR "5 engines" "hot staging" "Super Heavy" -wikipedia`；`"Starship" "Flight 12" OR "Flight 13" OR "Flight 14" OR "Flight 15" "5 engines" OR "five engines" "hot" OR "MECO" SpaceX`。
- **結果**：SpaceX 全部飛行頁時間表僅寫 `Super Heavy MECO (most engines cut off)`，未寫留火顆數；2026-05-12 *Introducing Starship V3* 介紹一體化熱分離環亦未提留火 5 顆；FAA 文件均未記載。另確認版本差異：Block 2（Flight 7 `F7_WEBCAST`）MECO 實測為 `33 -> 3` 顆，V3（Flight 12–15）據社群與維基觀察為 5 顆，文字一手來源均找不到。

### #8 `super_heavy.grid_fins_with_catch_hardpoints`（【找不到】）
- **查過的來源**：SpaceX Updates 2026-05-12 *Introducing Starship V3*（`spacex.com/updates` 並經 `laboffuture.com/live-updates/introducing-starship-v3` 核對全文）、SpaceX Updates 2026-11-07 *Returning Starship to the Launch Site*、SpaceX 2025-08-13 X 貼文轉引（Space.com 2025-08-18、TeslaOracle 2025-08-16）、FAA 2025/04 EA、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA。
- **關鍵字**：`"SpaceX" "Starship" "grid fins" "catch" "two" OR "three" "hardpoints" OR "catch points" OR "load"`；`"Super Heavy V3 Change Highlights" "catch point" OR "hot" OR "grid fins"`；`"Two of these fins have hardpoints" OR ("three" "grid fins" "two" "catch" "Super Heavy") -wikipedia`。
- **結果**：SpaceX 2026-05-12 原文寫 `"The number of grid fins has been reduced from four to three, with each fin now 50% larger and significantly stronger. These fins include a new catch point and have been re-clocked on the booster to support vehicle lift and catch operations."`，僅確認格柵翼具新 catch point，並未寫明是「2 片」還是「3 片」（2026-11-07 更新僅對 Ship 寫 `"its two catch fittings"`）。FAA 文件均無此數值。故 `2` 找不到一手來源。

### #9 `ship.height_block2`（【非正規】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates、SpaceX Flight 7 頁、SpaceX *Starship Users Guide*（2020）、FAA 2025/04 Tiered EA（Table 2 p. 10）、FAA 2026/01 LC-39A Final EIS（ES-8）、FAA 2026/02 RTLS EA、Wayback Machine（受阻）、Universe Magazine（2025-05-30，實測排除）、Cité de l'espace（2025-10-01，已直接瀏覽驗證）。
- **關鍵字**：`"The Road to Making Life Multiplanetary" "Starship" "V3" OR "V2" "propellant" OR "height" OR "engines" 2025 OR 2024`；`"52.1 m" OR "52.1 meters" "Starship" "Block 2" OR "V2"`；`"52.1m" "Starship" "Block 2" OR "Flight 7" OR "Version 2"`；`site:web.archive.org/web/2025 "spacex.com/vehicles/starship"`。
- **結果**：SpaceX 現行官網頁（`S15`）已更新為 V3（`52 m / 171 ft`，其中 171 ft = 52.12 m），不再列出 Block 2；FAA 2025/04 EA Table 2 僅列 2022 PEA 50 m 與 Upgraded 70 m 包絡；FAA 2026/02 RTLS EA 無尺寸；Wayback Machine 無法開啟；先前候選之 Universe Magazine（2025-05-30）該段係描述 **V3** 而非 Block 2，已排除不得混用。改引法國圖盧茲太空城 Cité de l'espace（2025-10-01，*IFT11: Starship 2.0's final flight*，已全文瀏覽核對），其明確區分一代 `50.3 m`、**Version 2（Block 2）`52.1 m`** 與 V3 維持同高，作為【非正規】來源。

### #10 `ship.propellant_mass`（已由【非正規】改列【推導】，來源等級 `primary` — 2026-12-07 複查紀錄）
- **查過的來源**：SpaceX Starship 現行官網頁（`S15`）、SpaceX Flight 7–11 現行官方頁面（`spacex.com/launches/starship-flight-7`..`11`）、SpaceX Updates 2025 年全部 8 篇公告（經官網 CMS API `https://content.spacex.com/api/spacex-website/updates` 逐篇全文檢索：`2025-02-24` *NEW YEAR. NEW SHIP. NEW LESSONS.*、`2025-03-03` *FUTURE OF BUILDING STARSHIP*、`2025-05-22` *FLY. LEARN. REPEAT.*、`2025-06-19` *Starship Static Fire Update*、`2025-08-15` *FLIGHT 9 AND SHIP 36 REPORT*、`2025-09-08` *THE FUTURE OF STARLINK DIRECT TO CELL*、`2025-09-18` *Evolving the Multi-User Spaceport*、`2025-10-30` *To the Moon and Beyond*）、*Starship Users Guide*（2020-03，全 6 頁無推進劑噸數）、Wayback Machine 之 SpaceX Flight 7 發射前 CMS JSON 快照（`2025-01-15T08:13:54Z`）與 `spacex.com/vehicles/starship/` 歷史快照（`2024-09-28T12:32:35Z` 與 `2025-05-30T16:13:42Z`）、FAA 2023 WR／2025/04 EA／2026/01 LC-39A EIS／2026/02 RTLS EA。
- **關鍵字**：`site:spacex.com "starship" "propellant" "1,500" OR "1,600" OR "3,400" OR "3,650"`；`"25 percent increase in propellant" OR "25% increase in propellant"`；CMS JSON 全文正規表達式 `propellant|25%|1,500|1,200`。
- **結果**：現行 `spacex.com/launches/starship-flight-7`（已被事後事故敘述覆寫）及 `spacex.com/updates` 2025 年全部 8 篇更新均未載推進劑容量或增幅比例；但以 `curl` 直接讀取 Wayback Machine 成功取得兩份 SpaceX 官方一手原始檔：(1) Flight 7 發射前官方任務頁 CMS JSON（`https://web.archive.org/web/20250115081354/https://content.spacex.com/api/spacex-website/missions/starship-flight-7`，`paragraphs[3]` / `id: 2701`）逐字記載首飛於 Flight 7 之升級版 Ship 具 **`"a 25 percent increase in propellant volume"`**；(2) V1 時期官網載具頁快照（`https://web.archive.org/web/20240928123235/https://www.spacex.com/vehicles/starship/`）逐字記載 V1 Ship 基準 **`"PROPELLANT CAPACITY 1,200 t / 2.6 Mlb"`**；且 Block 2 服役期間官網載具頁快照（`https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/`）亦直接列出 **`"HEIGHT 52 m / 171 ft | ... | PROPELLANT CAPACITY 1,500 t / 3.3 Mlb"`** 獨立印證。故改列為【推導】（`primary`），詳見「推導與類比說明」。

### #11 `ship.lox_mass`（【找不到】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates、SpaceX Flight 7–15 頁面、*Starship Users Guide*（2020）、FAA 2025/04 Tiered EA、FAA 2026/01 LC-39A Final EIS、FAA 2026/02 RTLS EA。
- **關鍵字**：`"1,170" "330" "liquid oxygen" "liquid methane" "Starship" -wikipedia`；`"1,170" "330" "2,860" "790" "Starship" "SpaceX"`。
- **結果**：所有 SpaceX 官方頁與四份 FAA 環評文件均無 Block 2 Ship 之 LOX／CH4 分拆數值；`-wikipedia` 檢索僅出現 Quora 問答貼文，無一手或可信技術文獻來源（註：`1,500 × 3.6 / 4.6 = 1,173.9 t`）。

### #12 `ship.ch4_mass`（【找不到】）
- **查過的來源**：同 #11。
- **關鍵字**：`"1,170" "330" "liquid oxygen" "liquid methane" "Starship" -wikipedia`。
- **結果**：同 #11，無任何一手來源公開 Block 2 Ship CH4 分量 `330 t`（註：`1,500 / 4.6 = 326.1 t`）。

### #13 `ship.rvac_engine_count_block4`（【非正規】— 範圍外 V4，不寫入 `vehicle.yaml`）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates、FAA 2025/04 Tiered EA（Table 2 p. 10）、FAA 2026/01 LC-39A Final EIS（§2.1.2）、FAA 2026/02 RTLS EA、Space.com（2026-11-16）、Teslarati（2026-11-15）、Elon Musk X 貼文 `https://x.com/elonmusk/status/2122141019894383027`（實測 `x.com` 阻擋自動瀏覽）。
- **關鍵字**：`"Starship" "9 engines" OR "6 Raptor Vacuum" OR "six Raptor Vacuum" OR "Block 4" OR "V4" SpaceX OR Musk`；`"Starship" "V4" "70m" OR "70 m" "9 engines" OR "6" "RVac" OR "vacuum" "x.com/elonmusk" OR "Musk" 2026`；`"x.com/elonmusk/status/" "Starship V4" "70m" OR "Vacuum" OR "9 engines" OR "60%"`。
- **結果**：FAA 2025/04 EA Table 2 p. 10 與 FAA 2026/01 LC-39A EIS §2.1.2 僅列 `Upgraded Starship: 9 engines`（總數包絡，無 SL／RVac 分拆亦未標 Block 4）；SpaceX 官網無 V4 規格頁；Elon Musk 於 2026-11-15/16 在個人 X 貼文（`status/2122141019894383027`，經 Space.com 2026-11-16 逐字引述）明言 `"Engine count will be raised to 9, with 3 more Raptor-Vacuum engines added"`（3 + 3 = 6 顆 RVac）。因個人 X 貼文依本專案規範屬 `unofficial`，標為【非正規】；且本專案產品範圍僅涵蓋 V3（及校準用 Block 2），V4 屬範圍外，僅保留於本表作參考，不寫入 `data/vehicle.yaml`。

### #14 `raptor.family.length`（【非正規】）
- **查過的來源**：SpaceX Starship 官網頁（`S15`，已直接瀏覽）、SpaceX Updates、*Starship Users Guide*（2020）、FAA 2025/04 EA、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA、Wayback Machine（初版受阻）、Wevolver。
- **關鍵字**：`"Raptor" "3.1 m" OR "2.9 m" "height" OR "length" site:spacex.com OR "SpaceX"`；`"Super Heavy" "3.1 m" "1.3 m" "Raptor" "spacex.com" OR "Users Guide" OR "User's Guide"`；`"3.1 m" "1.3 m" "Raptor" "spacex.com/vehicles/starship" OR "10.2 ft" OR "10 ft" "SpaceX"`。
- **結果**：現行 `spacex.com/vehicles/starship`（`S15`）顯示 Raptor 3 高度為 **`2.9 m / 9.5 ft`**（已入庫為 `raptor.raptor3.height` 一手值）；`3.1 m / 10.2 ft` 係早期 Raptor 1/2 時代官網未標版號之數字，FAA 與 *Starship Users Guide* 均無引擎長度，引工程彙整網站 Wevolver 歸檔之早期表作為【非正規】來源。

### #15 `raptor.raptor3.throttle_min_fraction`（【類比】，來源等級 `unofficial` — C97 專項查核）
- **查過的來源**：SpaceX Starship 官網頁（`S15`）、SpaceX Updates（含 2026-05-12 *Introducing Starship V3 / Raptor 3 Change Highlights* 與 2026-11-07 更新）、SpaceX *Starship Users Guide* Rev. 1.0（2020-03，p. 3 §LOADS）、SpaceX Flight 7/12–15 頁面、FAA Draft PEA Appendix G（2019，`FAA_APPG`）、FAA 2022 PEA、FAA 2025/04 Tiered EA（`media/94346`）、FAA 2026/01 LC-39A Final EIS、FAA 2026/02 RTLS Tiered EA（`PEAX-012-12-000-1758121750`）、NASA 2019 KSC Draft EA（`20190807_Final_DRAFT_EA_SpaceX_Starship.pdf`）、NASA NTRS、DLR 2025 論文（*CEAS Space Journal*，`elib.dlr.de/214509/1/s12567-025-00625-8.pdf`；EUCASS 2025，`elib.dlr.de/221988/1/EUCASS2025-641.pdf`）、Teslarati（2023-02-09）、HobbySpace（2020-08-21）。
- **關鍵字**：`"Raptor" "minimum throttle" OR "deep throttle" OR "40%" OR "20%" SpaceX OR Musk OR NASA OR FAA`；`"Raptor" "throttle" "40%" OR "20%" site:nasa.gov OR site:faa.gov OR site:ntrs.nasa.gov OR site:spacex.com`；`"Raptor 2" OR "Raptor 3" "minimum throttle" OR "throttle range" OR "deep throttle" "SpaceX" -reddit -quora`；`"x.com/elonmusk/status/1295553672454311941" OR ("90" "225" "Raptor" "minimum" "Elon Musk" "2020")`；`"1295553672454311941" OR ("90" "225" "tons" "Raptor" "min" "max" "Musk")`。
- **結果**：**全部一手官方文件均無 Raptor（1、2 或 3）最低節流數據**。SpaceX *Starship Users Guide* p. 3 僅定性稱引擎可節流；FAA Appendix G 僅給 100% 名目工況；四份 FAA 環評與 NASA/NTRS 均無節流下限；DLR 2025 僅從 Flight 2–4 上升段遙測反推近分離前推力降至 ~60%，非引擎下限。公開可見之 `40%`（`0.4`）係針對 **Raptor 2**（Teslarati 2023-02-09：`"40%, or 92 tons"`）與 **Raptor 1**（Elon Musk 2020-08-17 個人推文 `status/1295553672454311941`：`min ~90 t / max ~225 t = 40%`，經 HobbySpace 2020-08-21 轉錄），套用於 Raptor 3 屬於跨代【類比】，且參考來源本身均非官方一手文件，故標註【類比】、來源等級維持 `unofficial`。

### #16 `raptor.raptor3.l0.throttle_min`（【類比】，來源等級 `unofficial` — C97 專項查核）
- **查過的來源**：同 #15（SpaceX 官網／Updates／*Starship Users Guide* 2020／Flight 7–15、FAA Appendix G／2022 PEA／2025/04 EA／2026/01 LC-39A EIS／2026/02 RTLS EA、NASA 2019 KSC EA／NTRS、DLR 2025 論文、Teslarati 2023-02-09、HobbySpace 2020-08-21）。
- **關鍵字**：同 #15。
- **結果**：同 #15，無任何一手官方來源；由 Raptor 2 與 Raptor 1 節流下限 `0.4` 類比至 Raptor 3 L0 表下界，標註【類比】、來源等級維持 `unofficial`。

### #17、`#18` `raptor.raptor3_2024_target.{thrust_sl,isp_unlabelled}`（已升格為 `一手`／`primary` — 2026-12-07 官方端點驗證紀錄）
- **測試端點與結果**：
  1. `google:browse` 開啟 `https://x.com/SpaceX/status/1819772716339339664`：工具層阻擋（`Not able to browse the provided URL`）。
  2. `curl` 直連 `https://x.com/SpaceX/status/1819772716339339664`：回傳前端空殼 HTML，無貼文內文（需瀏覽器 JS 執行）。
  3. Wayback Machine CDX（`web.archive.org/cdx/search/cdx?url=x.com/SpaceX/status/1819772716339339664*`）：回傳空集合（`archive.org/wayback/available` 顯示 `20260813064257` 快照索引）。
  4. **X 官方公開 Syndication API** `https://cdn.syndication.twimg.com/tweet-result?id=1819772716339339664&token=x`：**HTTP 200 OK**，直接回傳 `@SpaceX`（`user.id_str: "34743251"`, `screen_name: "SpaceX"`）完整貼文 JSON，`created_at: "2024-08-03T16:29:59.000Z"`，逐字原文為 `"Raptor 3 (sea level variant)\n\nThrust: 280tf\nSpecific impulse: 350s\nEngine mass: 1525kg\nEngine + vehicle-side commodities and hardware mass : 1720kg https://t.co/zormSroZyh"`（同串續文 `id=1819795288116330594` 亦以 HTTP 200 驗證，`created_at: "2024-08-03T17:59:41.000Z"`）。
  5. **X 官方公開 oEmbed API** `https://publish.twitter.com/oembed?url=https://x.com/SpaceX/status/1819772716339339664`（HTTP 301 導向 `https://publish.x.com/oembed?...`）：**HTTP 200 OK**，回傳與 Syndication 完全一致之逐字內文與作者 `SpaceX (@SpaceX), August 3, 2024`。
- **結論**：已由 X 兩個獨立官方公開端點直接驗證 `@SpaceX` 原貼文全文與精確 UTC 時間戳，依專案規範升格為 `一手`（`primary`），並保留 #18「`350 s` 未標明海平面或真空」及「2024-08 目標設計，非飛行版 250 tf」之限制註記。

### #19 `flights.flight7.events.max_q`（【找不到】）
- **查過的來源**：SpaceX Flight 7 官方頁（`https://www.spacex.com/launches/starship-flight-7`，已直接瀏覽）、SpaceX Updates 2025-02-24 調查報告 *New Year. New Ship. New Lessons.*、FAA 2025/04 Tiered EA（p. 2 註腳 2）、FAA 2025-03-31 調查結案聲明（`https://www.faa.gov/newsroom/statements/general-statements`）、FAA 2026/02 RTLS EA、Wayback Machine（`20250116` `starship-flight-7` 快照，初版受阻；`20250115` 發射前快照僅含預估計畫時間表，非實測）。
- **關鍵字**：`site:spacex.com "starship-flight-7" OR "Seventh Flight Test" timeline OR "00:08:26" OR "146"`；`"Starship" "Flight 7" "00:03:42" OR "00:06:26" OR "00:01:02" -wikipedia`；`"FAA" "mishap" "Flight 7" "March 31, 2025" OR "March 28, 2025" site:faa.gov`。
- **結果**：SpaceX 現行 Flight 7 頁面已改為事後敘述、無時間表；2025-02-24 調查報告與 FAA 文件均無 Max-Q 時間。確認 `00:01:02`（62 s）原出於 SpaceX 發射前計畫表，屬計畫近似值而非實測遙測，且 C96 已確認官方直播引擎圖示不顯示節流動作（另 `data/reports/f7_max_q.json` 已由直播遙測推得 T+63 s 僅供交叉參考）。故無實測一手來源。

### #20 `flights.flight7.events.hot_stage_jettison`（【找不到】）
- **查過的來源**：同 #19（SpaceX Flight 7 頁、SpaceX 2025-02-24 調查報告、FAA 2025/04 EA、FAA 2025-03-31 聲明、FAA 2026/02 RTLS EA）。
- **關鍵字**：`"Flight 7" "hot-stage" "00:03:42" OR "00:03:31" "transonic" "00:06:26" "Max Q" "00:01:02"`。
- **結果**：全部一手文字文件均無熱分離環拋離時間（發射前計畫表為 `00:03:31` = 211 s；repo 現值 `222 s` 源自維基百科非官方目視估算，且 C96 確認 `F7_WEBCAST` 當時鏡頭未拍到拋離）。

### #21 `flights.flight7.events.booster_transonic`（【找不到】）
- **查過的來源**：同 #19。
- **關鍵字**：`"Starship" "Flight 7" "00:03:42" OR "00:06:26" OR "00:01:02" -wikipedia`；`"Flight 7" "hot-stage" "00:03:42" OR "00:03:31" "transonic" "00:06:26" "Max Q" "00:01:02"`。
- **結果**：全部一手文字文件均無助推器穿音速時間。確認 repo 現值 `386 s`（`00:06:26`）原係 SpaceX 發射前計畫表數字（非實測遙測），故找不到實測一手來源。

### #22 `flights.flight7.events.ship_loss_of_telemetry`（【找不到】）
- **查過的來源**：SpaceX Flight 7 官方頁（`https://www.spacex.com/launches/starship-flight-7`，已直接瀏覽）、SpaceX 2025-02-24 官方調查報告 *NEW YEAR. NEW SHIP. NEW LESSONS.*（`https://www.spacex.com/updates` 並經官網 CMS API 全文核對）、FAA 2025/04 Tiered EA（p. 2 註腳 2）、FAA 2025-03-31 結案聲明、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA。
- **關鍵字**：`"New Year. New Ship. New Lessons" "eight minutes" OR "8 minutes" OR "8:20" OR "8:26" OR "146"`；`"eight minutes and 20 seconds" OR "8 minutes and 20 seconds" "Starship" "Flight 7" SpaceX`；`"Starship" "Flight 7" "146 km" "8:26" OR "telemetry" "Spaceflight Now" OR "NASASpaceflight" OR "Ars Technica" OR "Space.com"`。
- **結果**：SpaceX Flight 7 頁面僅寫 `"Prior to the burn's completion, telemetry was lost with the vehicle after approximately eight and a half minutes of flight."`（約 510 s）；SpaceX 2025-02-24 調查報告寫 `"Telemetry from the vehicle was last received just over eight minutes and 20 seconds into flight."`（> 500 s），兩者皆為文字近似值，無任何文字一手來源給出精確秒數 `506 s`。精確值 `00:08:26` 存在於 repo 已入庫之一手直播 `F7_WEBCAST`，但 C96 僅擷取到 T+450 s，尚未讀幀驗證。

### #23 `flights.flight7.orbit.apogee_altitude`（【找不到】）
- **查過的來源**：同 #22（SpaceX Flight 7 頁、SpaceX 2025-02-24 調查報告、FAA 2025/04 EA、FAA 2025-03-31 結案聲明、FAA 2026/01 LC-39A EIS、FAA 2026/02 RTLS EA）。
- **關鍵字**：`"Starship" "Flight 7" "146 km" OR "146 kilometers" OR "00:08:26" OR "8:26" -wikipedia`；`"Starship" "Flight 7" "146" "webcast" OR "telemetry" OR "SpaceX" "8:26" OR "8:20"`。
- **結果**：全部文字一手文件均無 `146 km` 或任何軌道遠地點數值；該數值源自 `F7_WEBCAST` 在 T+08:26 斷訊瞬間之遙測疊字高度（且物理上為斷訊時刻高度，未必等同滑行至解體前之彈道遠地點）。須補擷取 `F7_WEBCAST` T+450–515 s 方可成為一手量測。

---

## 推導與類比說明

### #10 `data/vehicle.yaml` `ship.propellant_mass`（【推導】，來源等級 `primary`）
- **計算公式**：
  $$m_{\text{prop, Block 2}} = m_{\text{prop, V1}} \times (1 + 0.25) = 1{,}200\text{ t} \times 1.25 = 1{,}500\text{ t} = 1{,}500{,}000.0\text{ kg}$$
- **輸入來源**：
  1. **V1 Ship 基準推進劑容量 $m_{\text{prop, V1}} = 1{,}200\text{ t}$**（`primary`）：SpaceX 官方載具頁 *Starship*，Space Exploration Technologies Corp. (SpaceX)，Wayback Machine 存檔 `2024-09-28T12:32:35Z`（Flight 4–5 V1 時期），`https://web.archive.org/web/20240928123235/https://www.spacex.com/vehicles/starship/`，`STARSHIP` 規格區（2026-12-07 存取驗證）：
     > `"HEIGHT 50 m / 165 ft | DIAMETER 9 m / 29.5 ft | PROPELLANT CAPACITY 1,200 t / 2.6 Mlb | THRUST 1,500 tf / 3.3Mlbf | PAYLOAD CAPACITY 100 - 150 t"`
  2. **Flight 7（Block 2 Ship 首飛）推進劑容積增幅 `+25%`**（`primary`）：SpaceX 官方任務頁 *Starship's Seventh Flight Test*（發射前 CMS 原始 JSON），Space Exploration Technologies Corp. (SpaceX)，Wayback Machine 存檔 `2025-01-15T08:13:54Z`，`https://web.archive.org/web/20250115081354/https://content.spacex.com/api/spacex-website/missions/starship-flight-7`，`paragraphs[3]`（`id: 2701`，2026-12-07 存取驗證）：
     > `"A block of planned upgrades to the Starship upper stage will debut on this flight test, bringing major improvements to reliability and performance. ... Redesigns to the propulsion system, including a 25 percent increase in propellant volume, the vacuum jacketing of feedlines, a new fuel feedline system for the vehicle’s Raptor vacuum engines, and an improved propulsion avionics module controlling vehicle valves and reading sensors, all add additional vehicle performance and the ability to fly longer missions."`
- **物理假設與獨立一手印證**：
  - Flight 7 發射前原文表述為 `"a 25 percent increase in propellant volume"`（推進劑**體積**增加 25%）；將其等比換算為推進劑**質量**增加 25%，隱含假設 Block 2 Ship 與 V1 Ship 的液氧／液態甲烷貯箱有效混合比（O/F）與過冷推進劑充填密度相同。
  - 該推導值 `1,500 t` 另獲 Block 2 服役期間（Flight 7–9 時期）之 SpaceX 官方載具頁 *Starship* 快照直接逐字印證（Wayback Machine 存檔 `2025-05-30T16:13:42Z`，`https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/`，`STARSHIP` 規格區，`primary`）：`"HEIGHT 52 m / 171 ft | DIAMETER 9 m / 29.5 ft | PROPELLANT CAPACITY 1,500 t / 3.3 Mlb"`（官網頁面本身未印版號，與 Flight 7 發射前聲明相互印證確屬 Block 2 Ship）。

### #15、#16 `data/vehicle.yaml` `raptor.raptor3.{throttle_min_fraction,l0.throttle_min}`（【類比】，來源等級 `unofficial`）
- **目標參數**：Raptor 3 最低節流比例 `raptor.raptor3.throttle_min_fraction`（#15）與 Raptor 3 L0 表節流下界 `raptor.raptor3.l0.throttle_min`（#16），數值皆為 `0.4`（40%）。
- **參考系統**：
  1. **Raptor 2**（`unofficial`）：Teslarati 報導 *SpaceX Starship booster survives record-breaking 31-engine static fire*（2023-02-09，`https://www.teslarati.com/spacex-starship-booster-survives-most-powerful-static-fire-in-history/`，Incinerating rocket records 段）：`"Raptor is theoretically designed to throttle as low as 40%, or 92 tons (~200,000 lbf) of thrust."`（$92 / 230 = 0.40$）。
  2. **Raptor 1**（`unofficial`）：Elon Musk 個人 X 貼文（2020-08-17，`https://x.com/elonmusk/status/1295553672454311941`，經 HobbySpace 2020-08-21 `https://hobbyspace.com/Blog/?p=22569` 逐字轉錄）：`"Max demonstrated Raptor thrust is ~225 tons & min is ~90 tons, so they're actually quite similar."`（$90 / 225 = 0.40$）。
- **相似性理由**：Raptor 3 與參考系統 Raptor 1、Raptor 2 同屬 SpaceX Raptor 引擎家族，採用相同的全流量分級燃燒循環（FFSC，富氧與富燃雙預燃室分別驅動主氧渦輪泵與主燃渦輪泵）、相同的推進劑組合（過冷 LOX／LCH4）與家族名目混合比（O/F = 3.6），並執行相同的 Super Heavy 與 Starship 著陸反推深度節流任務，其氣態－氣態主噴注器壓降穩定機制與雙預燃室節流架構具直接家族延續性。
- **差異與限制聲明**：**Raptor 3 的室壓與渦輪泵改動對節流下限的影響未知**（Raptor 3 海平面額定推力由 Raptor 2 之 230 tf 提升至 250 tf，並將外部次級管路整合進殼體內建再生冷卻通道；更高額定室壓、冷卻流路壓降與渦輪泵工作包絡改動對低節流燃燒穩定性與泵喘振／汽蝕下限之實際影響無任何公開數據）。此外，兩項參考系統來源本身皆屬 `unofficial`（新聞報導與個人貼文），故本項標註為【類比】、來源等級維持 `unofficial`，不得作為驗證門檻。

---

## 給製作端的建議

1. **Starbase 2020 歷史座標（#1、#2）不寫入 `launch_site`，發射台座標以 G-03 為準**：SpaceX *Starship Users Guide* Rev. 1.0（2020-03，p. 4）所列 `"Boca Chica launch pad | 25.9971° N latitude, 97.1554° W longitude"` 發布於 2020-03，早於軌道發射台 OLP-A（Pad 1，2021 年起建），指涉當時的 Boca Chica 發射場而非 Pad 1；其位置與 G-03 查得之 FAA OE/AAA Tower 1 座標（`25.996097, -97.154706`）相差約 130 m（北約 110 m、西約 70 m），且原網址 `spacex.com/media/starship_users_guide_v1.pdf` 已下架、僅能由第三方鏡像讀到。**此歷史值不寫入 `launch_site`，發射台座標一律以已整合入 `main` 之 G-03 為準**（同時確認舊維基百科來源 `WIKI_STARBASE` 等應全數移除）。
2. **`super_heavy.hot_staging_engines_running`（#7）存在 Block 2 vs V3 構型混用風險**：`data/vehicle.yaml` 未分版本直接寫 `5`，但同檔 `flights.flight7.events.meco` 已從 `F7_WEBCAST` 一手量測確認 **Block 2（Flight 7）為 `33 -> 3` 顆**（中心 3 顆留火），`5` 顆僅屬 **V3（Flight 12–15）**。建議將該鍵拆分或改名標示構型（Block 2 = `3` 改 `sourced` 引 `F7_WEBCAST`；V3 = `5` 維持 `unofficial` 或量測 Flight 12–15 官方直播升格 `sourced`）。
3. **可由既有 `F7_WEBCAST` 補量測升格 `sourced` 的 Flight 7 數據（#19–#23）**：依監督審查 1 指示，`#19–#23` 可由已入庫之 `F7_WEBCAST`（`https://x.com/SpaceX/status/1879288668101497144`，`primary`）透過 C76／C77 影像管線補擷取 T+450–515 s 量測（其中 `ship_loss_of_telemetry = 506 s` 與斷訊瞬間高度 `146 km` 可直接讀幀升格 `sourced`，並於 `apogee_altitude` 註明為遙測中斷瞬間高度；`max_q = 62 s` 與 `booster_transonic = 386 s` 則源自發射前計畫表近似值）。
4. **`raptor.raptor3_2024_target.{thrust_sl,isp_unlabelled}`（#17、#18）改引 `@SpaceX` 官方一手貼文並移除 `BENZINGA_2024`**：本次已透過 X 官方 Syndication 與 oEmbed 端點直接驗證 `@SpaceX` 2024-08-03 貼文（`https://x.com/SpaceX/status/1819772716339339664`，`2024-08-03T16:29:59.000Z`）逐字原文。製作端可將兩筆由 `unofficial`（`BENZINGA_2024`）升格為 `sourced`（`kind: primary`），同時保留「2024-08 280 tf 目標設計（非飛行版 250 tf）、`350 s` 未標明海平面或真空、僅作報告比對不作驗證門檻」之 `note`。
5. **`ship.propellant_mass`（#10）、`ship.rvac_engine_count_block4`（#13）與 `raptor.family.length`（#14）處置建議**：
   - **#10（Block 2 Ship 推進劑 `1,500 t`）**：可由原維基 `S2`（`unofficial`）改標為 `derived`（由 2024-09-28 官網存檔 V1 `1,200 t` × Flight 7 發射前官方頁 `+25% propellant volume`，註明等推進劑密度／等 O/F 假設，並附 2025-05-30 官網存檔 `PROPELLANT CAPACITY 1,500 t / 3.3 Mlb` 作一手交叉印證），從而移除對維基百科 `S2` 的依賴。
   - **#13（V4 RVac `6` 顆）**：V4 不在本專案產品範圍（模擬器僅做 V3，輔以 Block 2 校準），**建議不寫入（或自 `data/vehicle.yaml` 移除）`ship.rvac_engine_count_block4`**。
   - **#14（`raptor.family.length = 3.1 m`）**：建議明註其為早期 Raptor 1/2 舊值（改引 Wevolver 轉錄，移除維基 `S3`），Raptor 3 一律採用已 `sourced` 之 `raptor.raptor3.height = 2.9 m`（`S15`）。
6. **`super_heavy.{lox,ch4}_mass_block3`（#5、#6）可選轉為 `derived`**：若 C97 需移除維基 `S1` 並壓低 V3 `unofficial` 條目數，可改由已 `sourced` 之 `super_heavy.propellant_mass_block3 = 3,650 t`（`S15`）與 `raptor.family.mixture_ratio = 3.60`（`FAA_APPG`）推導（`2,856.5 t` / `793.5 t`，標 `derived` 並註明等 O/F 假設）。
7. **Raptor 3 最低節流 `0.4`（#15、#16）改標類比（來源等級 `unofficial`）**：在 `data/vehicle.yaml` 中應明確記載參考系統為 Raptor 2（Teslarati 2023-02-09）與 Raptor 1（Musk 2020-08-17，移除維基 `WIKI_RAPTOR_2023`），寫明家族 FFSC 相似性理由與「Raptor 3 的室壓與渦輪泵改動對節流下限的影響未知」，並因來源本身為 `unofficial` 而禁止作為驗證門檻。
8. **移除所有維基百科來源與 C97 文件同步**：依監督審查 1 指示，`data/vehicle.yaml` 中殘留之維基百科來源（`S1`、`S2`、`S3`、`WIKI_RAPTOR_2023` 等）應於整合時一併清理；`docs/SPEC.md` §16.9 C97 要求之文件數字同步（README、§13 總數、C23 與 C57 說明）由製作端於整合時執行。

## 審查回覆

- **2026-12-07 修訂（逐條回應監督審查 `docs/gemini-review/G-01-review-1.md`）**：
  1. **必修 1（#1、#2：2020 年 Users Guide 座標不能當作 Pad 1 一手值）**：**已修改**。已將 #1、#2 之 `構型` 欄改為 `2020 年 Boca Chica 發射場（早於 OLP-A，不寫入 launch_site）`，`標註` 欄改為 `一手（歷史值，已由 G-03 取代）`，並於表格引用欄與「給製作端的建議」第 1 點明確寫明：該手冊發布於 2020-03（早於 2021 年起建之 OLP-A），與 G-03 之 FAA OE/AAA Tower 1 座標（`25.996097, -97.154706`）相差約 130 m（北約 110 m、西約 70 m），原網址已下架僅能由第三方鏡像讀取，**不寫入 `launch_site`，發射台座標以已整合入 `main` 之 G-03 為準**。
  2. **必修 2（#15、#16：最低節流 `0.4` 用在 Raptor 3 屬於類比）**：**已修改**。已將 #15、#16 之 `標註` 改為 `【類比】`、`來源等級` 維持 `unofficial`，在兩列均完整列出 Raptor 2（Teslarati 2023-02-09）與 Raptor 1（Musk 2020-08-17 / HobbySpace 轉錄）兩組來源與原文，並於「推導與類比說明」新增專節詳述參考系統、FFSC 家族相似性理由，以及差異聲明：**「Raptor 3 的室壓與渦輪泵改動對節流下限的影響未知」**。
  3. **必修 3（#17、#18：直接讀取 `@SpaceX` 官方貼文 `1819772716339339664`）**：**已修改並升格為 `一手`（`primary`）**。雖 `google:browse` 與直接抓取 `x.com` HTML 受阻，本次改以 `curl` 直接查詢 X 兩個官方公開端點——Syndication API（`https://cdn.syndication.twimg.com/tweet-result?id=1819772716339339664&token=x`，HTTP 200）與 oEmbed API（`https://publish.twitter.com/oembed?url=https://x.com/SpaceX/status/1819772716339339664` -> `publish.x.com/oembed`，HTTP 200）——成功取得 `@SpaceX` 官方原貼文逐字全文（`"Raptor 3 (sea level variant)\n\nThrust: 280tf\nSpecific impulse: 350s\nEngine mass: 1525kg\nEngine + vehicle-side commodities and hardware mass : 1720kg"`）與精確發文時間 `2024-08-03T16:29:59.000Z`。已將 #17、#18 改列 `一手`／`primary`，保留 #18「`350 s` 未標明海平面或真空」及 2024 目標設計註記，並於 `search_log` #17/#18 完整記錄所有測試端點與回應結果。
  4. **小修 1（#10：查核 SpaceX Flight 7 頁面與 2025 年 Updates 推進劑容量增幅原句）**：**已查證並改列為 `【推導】`（`primary`）**。已透過官網 CMS API（`content.spacex.com/api/spacex-website/updates`）逐篇核對 2025 年全部 8 篇 Updates 與現行 Flight 7–11 事後頁面（均無此句），繼而以 `curl` 自 Wayback Machine 成功取回 Flight 7 發射前官方任務頁 CMS JSON（`2025-01-15T08:13:54Z` 快照，`id: 2701`）原句 **`"Redesigns to the propulsion system, including a 25 percent increase in propellant volume..."`**，以及 V1 時期官網載具頁（`2024-09-28T12:32:35Z` 快照）基準值 **`"PROPELLANT CAPACITY 1,200 t / 2.6 Mlb"`**（並以 `2025-05-30T16:13:42Z` Block 2 時期官網快照直列之 **`"PROPELLANT CAPACITY 1,500 t / 3.3 Mlb"`** 交叉印證）。已將 #10 改為 `【推導】`（$1{,}200\text{ t} \times 1.25 = 1{,}500\text{ t}$，註明由體積增幅換算質量之等密度／等 O/F 假設），並更新 `search_log` #10 與「推導與類比說明」。
  5. **小修 2（#13：V4 不在產品範圍）**：**已修改**。保留 #13 作參考資訊，將 `構型` 欄改為 `範圍外（V4），不寫入 vehicle.yaml`，並同步更新 `search_log` #13、`## 摘要` 與「給製作端的建議」第 5 點。

- **2026-12-06 修訂（回應內部覆核 #24）**：
  1. **#9 `ship.height_block2` 與 `search_log` #9**：移除原誤引之 Universe Magazine（2025-05-30，該段係描述 V3 而非 Block 2），改引經全文瀏覽驗證之 Cité de l'espace（2025-10-01，*IFT11: Starship 2.0's final flight*）明確區分 V1（50.3 m）／Version 2（52.1 m）／V3 之原文摘錄，維持【非正規】。
  2. **#15、#16 `raptor.raptor3.{throttle_min_fraction,l0.throttle_min}`**：於 `構型` 欄明確區分查無 Raptor 3 專屬最低節流來源，Teslarati（2023-02-09）`"40%, or 92 tons"` 屬 Raptor 2、Musk（2020-08-17）推文屬 Raptor 1。
  3. **#14 `raptor.family.length`**：於引用欄明確加註 Wevolver 頁面「無發布日期」。
