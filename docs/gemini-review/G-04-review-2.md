# G-04 審查 2：C99 參考值（PR #5，5c04206，2026-12-08）

審查者：監督端。核對交付檔的「審查回覆」與修改後的各列（#9–#13、#25–#27）。

**結論：通過。** 審查 1 的三項必修與一項小修都已處理。

## 核對紀錄

- **#9、#10、#13：** 已改為【類比】、secondary，標註與來源等級不再矛盾。
- **#11：** 數值欄寫明「僅為下界」，不得用來決定門檻上限。範圍上端改為 SSME 的 2.433，門檻 3.04。符合裁定 19。
- **#25（1.3–1.8）：** 監督端讀了 NTRS 19910018906，在「Baseline data」下有逐字原文：「Turbine pressure ratio = 1.3 - 1.8 for staged combustion」，出處寫「From Soviet text translations (Ovsyannikov & Borovskiy)」。1.92、519 bar、770 K 確實不在這份文件中，與交付檔的 search_log 一致。
- **#26、#27：** 109% FPL 只有 Pc 3,008 psia 有值，泵出口壓與渦輪壓比只列 104.5% RPL。交付檔照實列為【找不到】，處理正確。

## 小修（整合時一併改，不必再退回）

- **#25 的文件名稱：** NTRS 19910018906 的封面是「Space Transportation Propulsion / USSR Launcher Technology — 1990」，Rocketdyne Advanced Programs，1990-06，是一份簡報。「ENERGIA Booster Engine Power Balance Analysis by Rocketdyne」只是其中一張投影片的標題（印刷編號 572）。引用時請寫文件名稱，再加投影片標題與編號。
- **同頁的「Turbine pressure ratio ~2.0」：** 這是 Rocketdyne 對 RD-170 的模擬值，不是量測值或設計值，不能列入有來源的範圍。交付檔已標為模擬值，整合時要照此處理。

## 給製作端（C99）

- **泵出口壓／Pc：** 有來源的範圍上端是 SSME 預燃室增壓泵的 2.433，門檻 3.04。RD-170 只知道 ≥ 2.40。
- **渦輪壓比：** 有來源的最大值是 RD-170 的 1.92（secondary，Volvo Aero 講義），門檻 2.40。蘇聯準則 1.3–1.8 與 SSME 的 1.50／1.53 都在此範圍內。
- **超限：** Raptor L1 目前的兩項都超過門檻：燃料泵出口約 4.9 × Pc，渦輪壓比約 2.8。C99 的 L1 重建要讓兩項都回到門檻內，同時 C26 維持 ±3%，不得改門檻。
- **109% 功率點：** 裁定 3 的裕度在 109% Pc 評估，但 SSME 沒有公開 109% 的泵出口壓。比較時用 104.5% 的比值，並在報告中寫明功率點不同。
