# 0001 數據來源與標記

日期：2026-11-30

## 決定

`data/vehicle.yaml` 中每個數值都是 `{value, unit, status, sources, note}` 物件。
`status` 只有三種：`sourced`（公開來源可查）、`design`（模擬器自訂）、`unverified`（有實體意義但沒有可靠公開值，程式不得使用）。

## 建檔時發現的問題（2026-11-30 查證）

- Super Heavy Block 2 推進劑：Wikipedia 資訊框寫 3,400 t、內文寫 3,650 t，互相矛盾，標 `unverified`。
- Ship Block 2 乾重 85 t：頁面本身標註「需要更好的來源」，標 `unverified`。
- Raptor 2 Isp 347 s：頁面表格未標示海平面或真空，標 `unverified`。C26 開工前需找到一手來源。
- O/F 3.6、燃燒室壓力 253 bar、噴嘴面積比 34.34、外型尺寸：頁面未標 Raptor 版本，保留為「家族」數值並在 note 註明。
- RVac 306 tf 是 2024 年 4 月馬斯克的目標值，不是實測，標 `unverified`。
- Flight 11 / 7 時間軸取自 Wikipedia，其來源為 SpaceX 官方任務頁；官方頁面尚未直接開啟核對（`primary_cited_not_yet_read`）。
- 抓取 Starship (spacecraft) 頁面時看到一段摘要提到「Flight 15 的 Ship 於 2026-11-14 被塔臂接住」。此句來自抓取工具的摘要而非原文，尚未查證。若屬實，規格書第 1.3 節「Ship 無捕捉實例」需要更新，C36 也可能有真實對照資料。

## 更正（2026-11-30，規格書 rev 188 審查後）

- 275 tf / 2,697 kN 屬於 **RVac 3**（真空版），不是海平面 Raptor 3 的真空推力。已用 Wikipedia 原始 wikitext 核對：正文寫 SpaceX 2026-05-12 V3 更新指「真空版 275 tf（由 258 tf 提升）」。所以 vehicle.yaml 改為 `raptor.rvac3.thrust_vac`。
- 258 tf 屬於 **RVac 2**，改為 `raptor.rvac2.thrust_vac`。
- 之前「推力差 245 kN 推出出口直徑 1.76 m、與 1.3 m 矛盾」的問題，原因就是誤把兩種引擎的推力相減；查明版本後矛盾消失。
- Raptor 2 的 347 s 改名為 `isp_unlabelled`，不可當海平面 Isp。
- Flight 12（2026-05-22）是第一次 V3 + Raptor 3 飛行，目前只有計畫時間軸，實際時間待從直播抄錄後才入檔。
