# G-33：C46、C84 RVac 2 噴嘴出口直徑與面積比出處

派工日期：2026-12-22　完成日期：2026-12-23

## 摘要

共 5 筆：找到一手 2 筆（RVac 2 噴嘴出口直徑 `2.3 m` 與引擎高度 `4.6 m`，均出自 SpaceX 官方載具頁 Block 2 時期歷史存檔，並由同表 `258 tf` 推力確證為 RVac 2），非正規 2 筆（DLR 2025 論文假設之 RVac 2 面積比 `100`，以及 2021 年訪談所述之 RVac 1 面積比 `~80`／目標 `90` 供版本區隔），類比 0 筆，推導 0 筆，找不到 1 筆（RVac 2 官方公開噴嘴面積比）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `raptor.rvac2.exit_diameter`（RVac 2 噴嘴出口直徑） | Block 2（V2）Starship／RVac 2（同表載明 `THRUST 258 tf`，對照 SpaceX Updates `#starship-v3` 確證為 RVac 2；2023-04-01 至 2025-07-04 歷次 V1／V2 存檔均相同） | 2.3（並列 `2.3 m / 7.5 ft`） | m | 一手 | primary | Starship (vehicle page), SpaceX, Wayback Machine 存檔 2025-05-30 16:13:42 UTC（repo 既有來源 `SPACEX_STARSHIP_20250530`；另經 2023-04-01、2024-09-28、2025-07-04 存檔交叉核對一致）, https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/ | RAPTOR ENGINES 節，Raptor Vacuum (RVac) 頁籤（2025-05-30 16:13:42 UTC；同頁 Starship 高度 52 m、推進劑 1,500 t、Super Heavy 高度 71 m、推力 7,590 tf、Raptor 海平面推力 230 tf） | "Raptor Vacuum (RVac) is a similar design to the Raptor engine, but features a larger exhaust section and a larger expansion nozzle to maximize the engine’s efficiency in space. Three RVacs will power Starship in addition to three Raptor engines. DIAMETER 2.3 m / 7.5 ft HEIGHT 4.6 m / 15.1 ft THRUST 258 tf / 568 klbf" | 2026-12-23 |
| 2 | `raptor.rvac2.height`（RVac 2 引擎高度，同表併附） | Block 2（V2）Starship／RVac 2（258 tf 真空推力） | 4.6（並列 `4.6 m / 15.1 ft`） | m | 一手 | primary | Starship (vehicle page), SpaceX, Wayback Machine 存檔 2025-05-30 16:13:42 UTC（另經 2023-04-01、2024-09-28、2025-07-04 存檔核對一致）, https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/ | RAPTOR ENGINES 節，Raptor Vacuum (RVac) 頁籤（2025-05-30 16:13:42 UTC） | "DIAMETER 2.3 m / 7.5 ft HEIGHT 4.6 m / 15.1 ft THRUST 258 tf / 568 klbf" | 2026-12-23 |
| 3 | `raptor.rvac2.area_ratio`（RVac 2 官方公開噴嘴面積比／膨脹比） | Block 2（V2）Starship／RVac 2（258 tf 真空推力） | — | 1 | 【找不到】 | none | 詳見 `search_log`（查核 SpaceX 載具頁 2022–2026 歷史存檔與現行頁、SpaceX Updates、`@SpaceX` X 貼文、FAA 2022 PEA 附錄 G／2025 Tiered EA／2026 LC-39A Final EIS，均未公開 RVac 2 面積比或喉部直徑） | — | — | 2026-12-23 |
| 4 | `raptor.rvac2.area_ratio`（DLR 獨立性能模型對 RVac 2 假設之面積比，次級分析參考） | Raptor 2 Vacuum（RVac 2，對照 258 tf／2,530 kN 推力） | ~100（Table 2 標為 `Assumed nozzle area ratio: 100`） | 1 | 【非正規】 | secondary | Comparison of SpaceX’s Starship with winged heavy-lift launcher options for Europe, Moritz Herberhold, Leonid Bussler, Martin Sippel, Jascha Wilken（DLR；CEAS Space Journal, doi:10.1007/s12567-025-00625-8）, Springer / DLR elib, 2025-05-05（修訂 2025-04-24）, https://elib.dlr.de/214509/1/s12567-025-00625-8.pdf | Sec. 2.1.1、Table 2（PDF 第 4 頁） | "The upper stage Raptor 2, featuring an enlarged nozzle, is referred to as RVAC by SpaceX. This engine has an exit diameter close to 2.3 m [21] considering pictures showing both Raptor variants integrated into the Starship base area. ... An expansion ratio of around 100 is consistent with the stated exit diameter." | 2026-12-23 |
| 5 | `raptor.rvac1.area_ratio`（歷史版本對照：RVac 1 膨脹比，**非 RVac 2**） | RVac 1（2021-07-30 訪談當時版本；當時 Raptor 2 尚未首次點火，不可用於 RVac 2） | ~80（目標提升至 90） | 1 | 【非正規】 | unofficial | Starbase Tour and Interview with Elon Musk（轉述 2021-07-30 與 Elon Musk 訪談）, Tim Dodd / Everyday Astronaut, 2021-08-11, https://everydayastronaut.com/starbase-tour-and-interview-with-elon-musk/ | Raptor 節 | "Raptor Vacuum has a brazed steel tube wall nozzle extension that has an expansion ratio of around 80, giving the engine a specific impulse (ISP) of 378 seconds. Musk noted that teams are hoping to get the expansion ratio up to 90, which would increase the ISP to 380 seconds." | 2026-12-23 |

## search_log

### 1. SpaceX 官方載具頁歷史存檔時間線核對（佐證 #1、#2 版本歸屬，並確認 #3 無面積比）
- **查核來源**：Wayback Machine CDX 索引與 HTML 原文（`https://www.spacex.com/vehicles/starship/`，2021–2026 年共檢視多筆代表性存檔，並與現行頁比對）：
  - `2022-06-09`（`20220609175648`）、`2022-12-01`（`20221201163756`）、`2023-01-15`（`20230115221530`）、`2023-03-06`（`20230306202506`）：僅列海平面 `Raptor`（`1.3 m`、`3.1 m`、`230 tf`），尚無 `Raptor Vacuum (RVac)` 頁籤。
  - `2023-04-01`（`https://web.archive.org/web/20230401074918/https://www.spacex.com/vehicles/starship/`，IFT-1 前夕，V1／Raptor 2 時期，Ship `50 m`／`1,200 t`、Super Heavy `69 m`／`7,590 tf`）：首次出現 `Raptor Vacuum (RVac)` 頁籤，列 `DIAMETER 2.3 m / 7.5 ft`、`HEIGHT 4.6 m / 15.1 ft`、`THRUST 258 tf / 568 klbf`；海平面頁籤列 `DIAMETER 1.3 m / 4.2 ft`、`HEIGHT 3.1 m / 10.2 ft`、`THRUST 230 tf / 507 klbf`。
  - `2023-06-03`（`20230603201014`）與 `2024-09-28`（`https://web.archive.org/web/20240928123235/https://www.spacex.com/vehicles/starship/`，repo 來源 `SPACEX_STARSHIP_20240928`，V1 時期，Ship `50 m`／`1,200 t`、Super Heavy `71 m`／`7,590 tf`）：RVac 頁籤維持 `2.3 m / 7.5 ft`、`4.6 m / 15.1 ft`、`258 tf / 568 klbf`。
  - `2025-05-30`（`https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/`，repo 來源 `SPACEX_STARSHIP_20250530`，Block 2／V2 時期，總高 `123 m`、Ship `52 m`／`1,500 t`、Super Heavy `71 m`／`7,590 tf`）與 `2025-07-04`（`https://web.archive.org/web/20250704184734/https://www.spacex.com/vehicles/starship/`，2025 年 8 月網站改版為 Angular SPA 前最後一批靜態 HTML）：RVac 頁籤仍明確列 `DIAMETER 2.3 m / 7.5 ft`、`HEIGHT 4.6 m / 15.1 ft`、`THRUST 258 tf / 568 klbf`。
  - `2026-12-23` 現行頁（`https://www.spacex.com/vehicles/starship/`，V3／Block 3 時期，總高 `124 m`、Ship `52 m`／`1,600 t`、Super Heavy `72 m`／`8,240 tf`、Raptor 海平面 `250 tf`、RVac 3 `275 tf`）：僅列直徑、高度、推力，未列面積比；且由 `S3a`（`https://www.spacex.com/updates#starship-v3`）原文 `"sea-level variants now producing 250 tf … up from 230 tf, while vacuum engines produce 275 tf … up from 258 tf"` 可完全確認 2023–2025 年存檔之 `258 tf` 頁籤對應 **RVac 2**。

### 2. RVac 2 官方公開噴嘴面積比與獨立照片量測查核（#3【找不到】）
- **查核來源 1（SpaceX 官方 X 貼文與 Updates）**：
  - 透過 `publish.x.com/oembed` 讀取 `@SpaceX` 2024-08-03 貼文（`https://x.com/SpaceX/status/1819795288116330594` 與 `1819772716339339664`）：僅列 Raptor 1／2／3 海平面版推力、比衝、質量，無 RVac 2 噴嘴幾何或面積比。
  - 查核 `https://www.spacex.com/updates#starship-v3`（repo `S3a`）：僅載推力與質量，無面積比。
- **查核來源 2（FAA 官方環境評估文件）**：
  - 2022 PEA 附錄 G（`Appendix_G_Exhaust_Plume_Calculations.pdf`，repo `FAA_APPG`）：僅模擬 2019 年 Raptor 助推器海平面引擎（面積比 `34.34:1`、喉部半徑 `4.362 in`），不含 RVac。
  - 2025-04 Boca Chica Final Tiered EA（`https://www.faa.gov/media/94346`，全文 293,915 字元）：檢索 `rvac`、`vacuum`、`nozzle`、`expansion ratio`、`area ratio`、`exit diameter`、`2.3 m`、`raptor`，僅提及混合比 `3.6:1` 與引擎數量上限（6–9 台 Ship 引擎），無 RVac 噴嘴幾何。
  - 2026-01 LC-39A Final EIS Executive Summary（`https://www.faa.gov/space/stakeholder_engagement/spacex_starship_ksc/SpaceX-SSH-LC-39A-Final-EIS_Executive-Summary.pdf`，全文 106,803 字元）：同樣無 RVac 噴嘴幾何。
- **查核來源 3（公開攝影量測與社群資料庫）**：
  - 檢索 `spacecraft-models/starship`（`https://github.com/spacecraft-models/starship/blob/main/dimensions.md`）、Ringwatchers（`s33-aft`、`s33-tanks`）、NASASpaceflight 與 Reddit（`r/spacex`、`r/SpaceXLounge`），關鍵字 `RVac 2`、`Ship 33..38`、`photogrammetry`、`pixel`、`nozzle diameter`。
  - 結果：`spacecraft-models/starship` 僅對 SpaceX 2025 年 5 月公開之 **RVac 3 SN8** 與 Raptor 3 SN6 合照做像素量測（估得 `2.3 m ± 0.2 m`）；對 **RVac 2 SN580**（McGregor 拖車畫面）僅量得全長約為出口直徑之 `1.95` 倍（`4.5–4.7 m`），未針對 Block 2 Ship 獨立量測 RVac 2 出口直徑。其餘論壇討論（如 2021-04 Reddit 對 McGregor 試車台照片之目測估計 `~2.3 m`）均屬 RVac 1 時期。
- **結論**：RVac 2 噴嘴出口直徑已有 SpaceX 官方歷史存檔之一手值 `2.3 m`（#1），但官方從未公開 RVac 2 之面積比或喉部直徑，故 #3 標註為【找不到】。

### 3. DLR 2025 論文（#4【非正規】）與 2021 訪談（#5【非正規】）查核說明
- **#4（DLR 2025 論文，Herberhold et al., *CEAS Space Journal*）**：雖為同儕審查期刊論文，但該文對 RVac 2 出口直徑 `2.3 m` 係轉引 Wikipedia（Ref. 21，2024-05-05 版）並對照 SpaceX 網站 `258 tf`（Ref. 1，2024-08-05 讀取），而 `expansion ratio ≈ 100`（Table 2 `Assumed nozzle area ratio: 100`）為作者假設 RVac 2 與海平面 Raptor 2 共用喉部後所設定之建模值，非 SpaceX 實測／官方公布數據，故依規範標為【非正規】（`secondary`）。該文亦指出以 300 bar 與面積比 100 算得真空推力（2,369.6–2,380.5 kN）比官方 258 tf（2,530 kN）低約 6.3%。
- **#5（Everyday Astronaut 2021-08-11 整理 Elon Musk 2021-07-30 訪談）**：屬轉述訪談（非正式規格表）且時間點為 **RVac 1** 時期（訪談時 Raptor 2 預計於 2021 年 8 月底才首次點火），文中 `~80`（目標 `90`）僅代表 2021 年中 RVac 1 之設計狀態，不可混用於 RVac 2，故標為【非正規】（`unofficial`）並列為版本區隔對照。

## 推導與類比說明

本件無【推導】或【類比】項目。

## 給製作端的建議

1. **`raptor.rvac2.exit_diameter` 已有直接一手官方出處（`2.3 m`），可解除「未找到」限制**：
   - `data/vehicle.yaml` 目前於 `raptor.rvac2.area_ratio` 備註寫「`The official 2.3 m belongs to the RVac 3 tab and is not used here; the RVac 2 exit diameter has not been found yet.`」。
   - 本次查核 repo 既有一手存檔 `SPACEX_STARSHIP_20250530`（`https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/`，Block 2 時期，Ship `52 m`／`1,500 t`）以及 `2023-04-01`、`2024-09-28`（`SPACEX_STARSHIP_20240928`）、`2025-07-04` 存檔，其 `Raptor Vacuum (RVac)` 頁籤均同時刊載 `DIAMETER 2.3 m / 7.5 ft`、`HEIGHT 4.6 m / 15.1 ft` 與 `THRUST 258 tf / 568 klbf`。對照 `S3a`（`275 tf … up from 258 tf`），該頁籤即為 **RVac 2**，證明 `2.3 m` 並非僅屬於現行 RVac 3 頁籤，而是 SpaceX 在整個 Raptor 2／RVac 2 時期（Block 1 與 Block 2）即已公開的一手尺寸。
2. **面積比與室壓校準建議（對照監督裁定 27）**：
   - 製作端可於 `data/vehicle.yaml` 新增一手項目 `raptor.rvac2.exit_diameter: 2.3 m`（來源 `SPACEX_STARSHIP_20250530`，`status: sourced`），取代目前僅由推力校準所隱含之 `2.41 m`（面積比 `118.4`，推力 ±0.5 tf 即造成 112–124 之病態敏感度）。
   - 由於 RVac 2 的官方面積比與自有喉部仍為【找不到】（#3），若比照裁定 27 對 RVac 3 的做法，以 `D = 2.3 m` 搭配既有 FAA 附錄 G 類比喉部半徑 `0.1107948 m` 決定面積比（`107.7`，`status: simulated`），並改以 `258 tf` 校準 RVac 2 之額定燃燒室壓力，則須由監督端審定是否比照 MA-005 納入 `raptor.rvac2`（裁定 27 第 2 節已註記在 `2.3 m` 假設下 RVac 2 需約 `+0.4 %` 修正）。
3. **外觀高度尺寸補充**：
   - 同頁存檔亦提供 RVac 2 引擎高度 `4.6 m / 15.1 ft`（#2），若未來建立 Block 2 外觀資產可直接引用 `SPACEX_STARSHIP_20250530`。

## 審查回覆

（初次提交，無審查意見待回覆。）
