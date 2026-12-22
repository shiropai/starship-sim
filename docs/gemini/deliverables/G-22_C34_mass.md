# G-22：C34、C85、C87 質量與 V4 高度補全

派工日期：2026-12-19　完成日期：2026-12-19

## 摘要

共 5 筆：找到一手 2 筆（`super_heavy.propellant_mass_block2` 確認為 3,400 t，並以現行 V3 官網 3,650 t 對照查核，徹底釐清維基百科 `S1` 正文與資訊框之矛盾），非正規 2 筆（`ship.dry_mass_block2` 愛好者直播遙測反演估計 161 ± 3.6 t；`ship.height_v4` 由 Musk 原貼文確認 ~70 m 明確指 V4 Ship 上級，屬模擬器產品範圍外），類比 0 筆，推導 0 筆，找不到 1 筆（`ship.dry_mass_block3` 無官方、同儕審查或具完整推導過程之公開值）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `super_heavy.propellant_mass_block2` | Block 2（V2）Super Heavy（Flight 7–11；對應同頁 123 m 全箭、52 m / 1,500 t Ship 與 230 tf Raptor 2） | 3,400,000（3,400 t） | kg | 一手 | primary | SpaceX，*Starship* 官方載具頁（Block 2 時期 Wayback Machine 快照，即 repo 既有 `SPACEX_STARSHIP_20250530`），SpaceX，2025-05-30，https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/ | `SUPER HEAVY` 規格表（快照時間 2025-05-30T16:13:42Z） | `"SUPER HEAVY ... HEIGHT 71 m / 232 ft DIAMETER 9 m / 29.5 ft PROPELLANT CAPACITY 3,400 t / 7.5 Mlb THRUST 7,590 tf / 16.7 Mlbf"` | 2026-12-19 |
| 2 | `super_heavy.propellant_mass_block3`（對照查核：釐清維基 `S1` 正文 3,650 t 出處） | Block 3（V3）Super Heavy（Flight 12–15；對應同頁 124 m 全箭、52 m / 1,600 t Ship 與 250 tf Raptor 3） | 3,650,000（3,650 t） | kg | 一手 | primary | SpaceX，*Starship* 官方載具頁（現行 V3 時期，即 repo 既有 `S15`），SpaceX，2026，https://www.spacex.com/vehicles/starship/ | `Super heavy` 規格表（網頁版面） | `"Super heavy ... Height 72 m / 236 ft Diameter 9 m / 29.5 ft Propellant capacity 3,650 t / 8 Mlb Thrust 8,240 tf / 18.1 Mlbf"` | 2026-12-19 |
| 3 | `ship.dry_mass_block2` | Block 2（V2）Ship 上級（Flight 7–11 平均；不含 35 t 著陸備用推進劑與 18 t 模擬酬載） | 161,000 ± 3,600（161 ± 3.6 t） | kg | 【非正規】 | unofficial | `u/flshr19`，*Block 2 Starship dry mass estimate from IFT flight data*，Reddit `r/SpaceXLounge`（愛好者以官方 IFT-7 至 IFT-11 直播遙測反演火箭方程式），2025-10-23，https://www.reddit.com/r/SpaceXLounge/comments/1oe4c1v/block_2_starship_dry_mass_estimate_from_ift/ | 主文與作者留言回覆（2025-10-23） | `"I have analyzed the flight data for the five Block 2 Starship test flights (IFT 7 thru 11). ... The average dry mass values for those five test flights are: Block 2 Booster: 281t +/- 11.4t. Block 2 Ship: 161t +/- 3.6t."` | 2026-12-19 |
| 4 | `ship.dry_mass_block3` | Block 3（V3）Ship 上級（Flight 12–15） | — | kg | 【找不到】 | — | 查無 SpaceX 官方、FAA、NASA、Musk 貼文／訪談、同儕審查論文或具推導過程之公開量測（詳見下方 `search_log`） | — | — | 2026-12-19 |
| 5 | `ship.height_v4` | 範圍外（Block 4 / V4 Ship 上級，不寫入模擬器 V3 產品構型） | ~70 | m | 【非正規】 | unofficial | Elon Musk（`@elonmusk`）個人 X 帳號貼文，2026-11-16（美東時間 2026-11-15 晚間），https://x.com/elonmusk/status/2122141019894383027 （透過 X 官方 oEmbed 端點 `https://publish.twitter.com/oembed?url=https://x.com/elonmusk/status/2122141019894383027` 讀取；另見 Space.com `S4` 2026-11-16 報導） | 貼文時間 2026-11-16（Flight 15 Ship 捕捉隔日） | `"Starship V4 will be ~70m long, which is roughly a 40% length increase and allows >60% more propellant load. Engine count will be raised to 9, with 3 more Raptor-Vacuum engines added, and these will be higher thrust V4 engines."` | 2026-12-19 |

## search_log

### #1、#2 `super_heavy.propellant_mass_block2`（維基 `S1` 3,400 t vs 3,650 t 矛盾溯源）
- **矛盾成因（查核維基百科 `SpaceX Super Heavy` wikitext 原碼）**：
  - 維基 `S1` 資訊框將 Block 2 與 Block 3 分列：**Block 2 Super Heavy** 標 `3,400,000 kg`（腳註 `<ref name="spacex-homepage">` 指向 `https://www.spacex.com/vehicles/starship/`，存取日 `2025-10-14`，即 Flight 11 最後一次 Block 2 飛行隔日）；**Block 3 Super Heavy** 標 `3,650,000 kg`（腳註 `<ref name="B3">` 指向 Ryan Weber，2025-05-30，NASASpaceFlight *The Future of the Starship Program, Block 3 and Mars*）。
  - 維基 `S1` 正文 `Tanks` 段寫 `"The booster's two tanks hold a combined 3,650 t (8,050,000 lb) of propellant"`，卻未標明為 Block 3 且沿用舊腳註 `<ref name="spacex-homepage">`，導致編輯者在 2026 年隨官網改版更新正文為 V3 的 3,650 t 後，與資訊框 Block 2 的 3,400 t 呈現表面矛盾。
- **一手原件驗證**：
  1. 以 `curl` 直接檢索 Wayback Machine 之 `SPACEX_STARSHIP_20250530`（`https://web.archive.org/web/20250530161342/https://www.spacex.com/vehicles/starship/`，與 repo 已採信之 Block 2 Ship `1,500 t` 同一份官方快照）：同頁載明全箭 `HEIGHT 123 m / 403 ft`、Ship `HEIGHT 52 m / 171 ft` / `PROPELLANT CAPACITY 1,500 t / 3.3 Mlb`、Raptor 2 `THRUST 230 tf / 507 klbf`，而 Super Heavy 欄位明載 **`PROPELLANT CAPACITY 3,400 t / 7.5 Mlb`**（`HEIGHT 71 m / 232 ft`、`THRUST 7,590 tf / 16.7 Mlbf`）。另查詢 Wayback CDX 2025-09 至 2026-06 快照（如 `20250902200009`、`20251001045656`、`20260603042729`），因官網改採前端動態渲染，靜態 HTML 不含規格文字。
  2. 以瀏覽器實測現行官網 `https://www.spacex.com/vehicles/starship/`（`S15`，2026-12-19 讀取）：全箭 `124 m`、Ship `52 m` / `1,600 t`、Raptor 3 `250 tf`，Super Heavy 明載 **`Propellant capacity 3,650 t / 8 Mlb`**（`72 m`、`8,240 tf`），證實 `3,650 t` 專屬於 **Block 3（V3）**。
- **補充註記（Musk 2025-08-27 簡報圖之 3,250 t）**：維基百科另條目 `SpaceX Starship` 資訊框將 Block 1 與 Block 2 Super Heavy 推進劑皆列為 `3,250 t`，腳註指向 Elon Musk 2025-08-27 個人 X 貼文（`https://x.com/elonmusk/status/1960812698037518540`）。經 X oEmbed 讀取該貼文原文為 `"This slide needs an update, but gives a rough idea of what we’re aiming for with V3 and V4."`，屬附帶過時免責聲明之非正規個人貼文簡報圖；相較之下，SpaceX 官網 Block 2 時期正式規格表（`SPACEX_STARSHIP_20250530`）之 `3,400 t` 為一手正式數據，且與同快照已入庫之 Block 2 Ship `1,500 t` 口徑一致。

### #3 `ship.dry_mass_block2`（【非正規】）
- **為何找不到一手來源**：
  - 既有 `data/vehicle.yaml` 已查核 SpaceX 官網 `S15`、飛行頁 `S5a`/`S6a`、FAA 2025/04 Boca Chica EA（`FAA_EA2025`）、FAA 2026/01 LC-39A Final EIS（`FAA_KSC_EIS`）、NTRS 與 AIAA Crossref，均無 Ship 乾重。
  - 本次擴大查核：
    1. **SpaceX 官方 Updates CMS API**（`https://content.spacex.com/api/spacex-website/updates`，遍歷至 2026-09-15 全部文章）：無任何文章公開 Block 2 Ship 乾重。
    2. **維基 `S2` 既有條目溯源**：查核 `SpaceX Starship (spacecraft)` wikitext，其資訊框 `Block 2: 85 t` 僅引用 2025-02-04 ReadWrite 媒體文章（`readwrite.com`，已為失效連結且被維基標註 `Better source needed`；`85 t` 實為 2018–2019 年早期不鏽鋼構想目標值，並非 Block 2 實測或官方規格）；同條目 `Block 1: ~100 t` 則引用 Everyday Astronaut 2021-08-11 訪談（`https://everydayastronaut.com/starbase-tour-and-interview-with-elon-musk/`），原文係指 2021 年早期原型 **S20**（`"With a full heatshield, S20's dry mass will 'hopefully not be much more than 100 tonnes.'"`），不可套用於加長至 52.1 m、增設防熱背襯與新翼面之 Block 2。
    3. **SpaceX 簡報與媒體／同儕審查文獻**：檢索關鍵字 `"Starship" "dry mass" "Block 2" OR "V2" "Elon Musk" OR "SpaceX"`、`"The Road to Making Life Multiplanetary" SpaceX 2025 "dry mass"`、`"Everyday Astronaut" "Elon Musk" "dry mass" Starship 2024 OR 2025 OR 2026`、`"Block 2" "Ship" "dry mass" site:nasaspaceflight.com OR site:ringwatchers.com OR site:arstechnica.com OR site:payloadspace.com`、`"SpaceX" "Starship" "dry mass" "FAA" filetype:pdf`。其中同儕審查論文 Herberhold, Bussler, Sippel 等（DLR，*CEAS Space Journal* 2025-04-24，`https://elib.dlr.de/214509/1/s12567-025-00625-8.pdf`，Table 3）以由下而上質量模型給出 Ship 乾重 `118 t`、Booster `311 t`，但原文明確標示為 **`V1 Starship and Super Heavy`**（對應 IFT-3 至 IFT-5），並非 Block 2。
    4. **愛好者遙測反演分析（【非正規】）**：Reddit `r/SpaceXLounge` 用戶 `u/flshr19` 於 2025-10-23 發表對全部 5 次 Block 2 試飛（IFT-7 至 IFT-11）官方直播遙測覆疊資料之火箭方程式迭代反演（`https://www.reddit.com/r/SpaceXLounge/comments/1oe4c1v/block_2_starship_dry_mass_estimate_from_ift/`），得 **Block 2 Ship 乾重 `161 ± 3.6 t`**（明註不含主／副槽內 35 t 著陸推進劑與 18 t 模擬 Starlink 酬載；其先前 2025-09-12 涵蓋 IFT-7 至 IFT-10 之初步版本為 `164 ± 1.4 t`）。此為論壇愛好者獨立推算，屬 `unofficial`（【非正規】），僅作參考先驗，不可作為驗證門檻。

### #4 `ship.dry_mass_block3`（【找不到】）
- **查過的來源、關鍵字與結果**：
  1. **SpaceX 官方 Updates CMS API**（`https://content.spacex.com/api/spacex-website/updates`）：查核 2026-05-12 *Introducing Starship V3*（`S3a`）全文，僅揭露海平面 Raptor 3 單顆質量由 `1,630 kg` 降至 `1,525 kg`，並稱 `"Overall vehicle-level mass savings reach approximately 1 ton per engine"`，未公布 V3 Ship 總乾重。
  2. **SpaceX 官方載具頁 `S15`（2026-12-19 讀取）**：僅列 V3 Ship 高度 `52 m`、推進劑 `1,600 t`、推力 `1,614 tf`，無乾重欄位。
  3. **SpaceX 簡報、S-1／IPO 報導、FAA 文件與技術媒體**：檢索 `"V3" "Ship" "dry mass" "Flight 12" OR "Flight 13" OR "Flight 14" OR "Flight 15"`、`"Starship" "V3" "dry mass" "SpaceX" "S-1" OR "presentation" OR "webcast" 2026`、`"Starship V3" "dry mass" "165" OR "170" OR "150" OR "140" OR "130" OR "120" "tons" OR "tonnes" 2026`。ESPI 2026-05 報告、Teslarati、New Space Economy 等均無 V3 Ship 乾重官方值。
  4. **論壇零星留言（未達可採信引用門檻）**：檢索 `site:reddit.com` 僅見零星未附計算過程與誤差範圍之單句留言（例如 2026-11-20 `r/SpaceXLounge` 貼文 `1y1gw2u` 中 `u/flshr19` 隨口提及 `"The dry mass of S42 is about 170t (metric tons)"`、2026-07-14 `r/SpaceXMasterrace` 貼文 `1uwjkip` 匿名留言稱 `"flight 12 telemetry also suggests the V3 ship is ~165 tons dry"`，以及 Medium 評論文章假設 `150 t` 作估算前提），皆缺乏獨立推導方法與原始遙測對照，故本項嚴格標註為 **【找不到】**。

### #5 `ship.height_v4`（【非正規】）
- **為何標【非正規】**：該數值僅出自 Elon Musk 個人 X 帳號（`@elonmusk`）於 2026-11-16（美東時間 2026-11-15 晚間，Flight 15 首次成功以塔臂捕捉 Ship 42 隔日）之貼文，尚未見於 `@SpaceX` 官方帳號、`spacex.com/vehicles/starship/` 官方規格表或具構型對應之 FAA 正式核定文件（FAA `FAA_EA2025` Table 2 與 `FAA_KSC_EIS` §2.1.2 僅列升級包絡上限 Ship 70 m／Booster 80 m／全箭 150 m，未命名為 V4）。
- **直讀原貼文與「是否指 Ship」之判定**：
  - 查核 `https://x.com/elonmusk/status/2122141019894383027`（X Syndication API 回傳空物件；改以 X 官方 oEmbed 端點 `https://publish.twitter.com/oembed?url=https://x.com/elonmusk/status/2122141019894383027` 成功取得逐字全文），並與 Space.com 2026-11-16 報導（`S4`）交叉核對完全一致。
  - 原文三項內證**明確指向 Ship（上級）V4，而非 Super Heavy**：
    1. `"~70m long, which is roughly a 40% length increase"`：現行 V1/V2/V3 Ship 高 50–52 m（增加 ~35–40% 約為 70 m）；而 Super Heavy 在 Block 2/V3 已達 71–72.3 m，70 m 不可能是 Super Heavy 增高 40%。
    2. `"allows >60% more propellant load"`：V3 Ship 推進劑 1,600 t 增加逾 60% 即 >2,560 t，吻合 FAA 升級包絡之 Ship 2,650 t 上限。
    3. `"Engine count will be raised to 9, with 3 more Raptor-Vacuum engines added"`：現行 Ship 配 6 顆引擎（3 海平面 + 3 RVac），加 3 顆 RVac 恰為 9 顆（Super Heavy 為 33 顆且無 RVac）。
  - 另查核 Elon Musk 2025-08-27 貼文（`https://x.com/elonmusk/status/1960812698037518540`，經 X oEmbed 驗證原文：`"V4 is 2027. Probably closer to 150m height and 7500 tons."`），與 2026-11-16 貼文之 ~70 m Ship 相符（~70 m Ship + ~80 m Super Heavy ≈ 150 m 全箭，對應 FAA 包絡）。

## 推導與類比說明

本件無【推導】或【類比】項目。

## 給製作端的建議

1. **`super_heavy.propellant_mass_block2`（#1）可由 `unverified` 升格為 `sourced`（`3,400,000 kg`）並移除維基 `S1`**：repo 既有之一手快照 `SPACEX_STARSHIP_20250530`（`2025-05-30 16:13:42 UTC`）已明載 Block 2 Super Heavy `PROPELLANT CAPACITY 3,400 t / 7.5 Mlb`，且同頁對應 Block 2 Ship `1,500 t` 與 Raptor 2 `230 tf`。維基 `S1` 正文之 `3,650 t` 經查證實為 **Block 3（V3）** 數值（同現行 `S15`），誤植於未分版本之正文段落。建議製作端將 `super_heavy.propellant_mass_block2` 更新為 `3400000.0 kg`、`status: sourced`、`sources: [ SPACEX_STARSHIP_20250530 ]`，並可註明 Musk 2025-08-27 過時簡報圖之 `3,250 t` 差異供參考。
2. **`ship.dry_mass_block2`（#3）維持由 C34 / A3 實測校準，#3 僅作參考先驗**：SpaceX 從未公開 Block 2 Ship 乾重；維基 `S2` 資訊框之 `85 t` 源自失效媒體連結且屬早期構想值，應於 `data/vehicle.yaml` 移除 `S2` 參照。若 C34 / A3 需要非正規先驗參考，可於 `note` 或 `search_log` 註記愛好者 IFT-7 至 IFT-11 遙測反演值 `161 ± 3.6 t`（`unofficial`，不得作為驗證門檻），實測值仍應依 SPEC §16.6 A3 由 Flight 10 遙測校準並以 Flight 11 留出驗證。
3. **`ship.dry_mass_block3`（#4）維持 `unverified`（待 A3 後由 C85 推估）**：目前無任何官方或具推導過程之公開 V3 Ship 乾重數據。待 A3 校準取得 Block 2 Ship 乾重後，建議由 C85 依 SpaceX `S3a`（2026-05-12）揭露之 Raptor 3 單顆減重（`1,630 -> 1,525 kg`）與整箭級減重（`"approximately 1 ton per engine"`，6 顆引擎約減 6 t）建立 `simulated` 推估值並標示不確定度。
4. **`ship.height_v4`（#5）確認指 V4 Ship 上級，但屬產品範圍外**：已從 `@elonmusk` 2026-11-16 原貼文確認 `~70 m` 明確指 **Ship V4**。比照 G-01 #13（`ship.rvac_engine_count_block4`）監督審查結論，V4 不在本專案產品範圍（模擬器僅做 V3，輔以 Block 2 校準），建議自 `data/vehicle.yaml` 移除 `ship.height_v4` 或僅保留於規格註記中而不納入執行期參數。

## 審查回覆

（尚無審查紀錄。）
