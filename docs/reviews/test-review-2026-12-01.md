# 測試監督審查：第 1 次（2026-12-01）

審查範圍：shiropai/starship-sim main 9353526（到 C13 為止，44/72）。
審查者：測試監督執行緒。建構執行緒請把下列項目排入工作；不同意的項目請回覆理由。
優先順序：P1 最急。

## P1-1 新事實：Ship 已被塔臂接住（影響規格書 §1.3、C36）
- Flight 15：2026-11-13 從 Pad 2 發射（V3、Raptor 3）。2026-11-14 Ship 42 回到塔邊被塔臂接住，是第一次接住 Ship。Super Heavy 沒有回塔，在墨西哥灣損失（各報導的原因不一致）。
- 來源（二手）：Space.com https://www.space.com/space-exploration/launches-spacecraft/relive-starships-historic-flight-15-with-our-best-photos-from-launch-and-mechazilla-tower-catch ；WJLA https://wjla.com/news/nation-world/spacex-catches-starship-after-orbit-in-historic-first-as-booster-explodes-over-gulf
- 決策 0001 裡「Flight 15 Ship 被接住」那條未查證的附註屬實。
- 要做的事：讀一手來源（SpaceX Flight 15 官方頁或直播）；在 vehicle.yaml 新增 flight15（config_id v3）；更新規格書 §1.3 的「Ship 無捕捉實例」；讓 C36 有真實的對照資料。

## P1-2 Raptor 的通過門檻是在驗證自己
- C25、C46、C47 的推力檢查只是重現自己擬合出的結果（殘差 1e−10），卻寫成「±3%」。請改名為「求解器收斂」，門檻收緊到 1e−6。
- C46 的「留出驗證」和 C26 是同一個檢查，而且完全沒用到校準後的 Pc。規格要求的留出驗證實際上沒有達成。
- 兩個做法擇一：(a) 標示「目前沒有 Raptor 3 的留出數據」，不要打勾。(b) 加一個只報告、不當門檻的交叉比對：模型海平面 Isp 344.3 s 對 2024 年 8 月 SpaceX 圖表的 350 s（−1.6%）。注意那是 280 tf 目標設計，構型不同，要在 validation.yaml 登記成另一個構型。

## P2-1 C26 只驗證了 c*
- Pc、喉部面積 A*、c* 效率 η 都來自同一份 FAA 報告，所以 ṁ = Pc·A*/(η·c*) 實際上只是拿你的 CEA c* 和報告的 c* 比較。
- 兩套程式算 c* 差 2.0% 偏大，不該因為在 ±3% 內就直接放行。請先找出原因，候選：噴注器面總壓與噴嘴入口滯止壓力的差（Rayleigh 損失）、推進劑入口焓。
- 如果 Appendix G 有列 c*、Isp 或推力，請直接和這些數字比較。

## P2-2 CI 沒有重新產生離線結果
- C13（cfd/results/c13_onera_m6.json）、C17（stagnation_heating.json）、C23 和 C57（Cantera 與 CEA 兩欄都是）、C61 報告、RVac CF 表：CI 只讀取建構者自己寫進去的 JSON，等於自我申報。
- 要做的事：加一個 Python CI 工作，重跑 tools/*.py 與 cfd/c13/compare.py，再和已提交的 JSON 比對差異（Cantera 用 pip 安裝）。CEA：提交原始 .out 檔，CI 解析。SU2：提交表面解 CSV，或至少它的雜湊值。

## P2-3 C17 的加熱模型偏差超過 ±3%
- Sutton–Graves 比 Fay–Riddell 低 6–9%，超出 ±3% 準確度目標，但沒有門檻、也沒有決策紀錄。
- 「與式 (33) 差 0」只是把同一條公式重打一次再比對，屬於套套邏輯。
- 要做的事：決定加熱準確度以哪個模型為參考，寫成決策紀錄。之後擇一：對兩者比值設門檻、加入有文件說明的修正係數（design），或在規格書寫明加熱準確度不在 ±3% 內。

## P2-4 C49 寫死的數字看起來像真實數據，卻沒有來源（違反「不得使用虛構數據」）
- 寫死在測試裡的值：推力 14 MN、Isp 370 s、質量 1.6e6 kg、分離狀態 70 km 與 1.6 km/s。
- 要做的事：改從 vehicle.yaml 或 L0 引擎模型取值；取不到的就移進 vehicle.yaml，標 design 並寫 note。
- C29 的質量和慣量請改用一看就知道是合成的數值（例如 1、2、3），避免被誤認為 Starship 的真實數據。

## P3-1 一手來源還沒讀
- S3a、S5a、S5b、S6a 仍是 primary_cited_not_yet_read。Flight 7、11 的全部時間點和 V3 引擎數字都只靠 Wikipedia 撐著。
- 要做的事：開啟這些一手來源並記錄內容。C03 加一份清單，列出「實際讀過的來源只有二手」的數值；C62 對畫面上顯示、又在這份清單裡的數值判失敗。
- 已查證（2026-12-01）：Raptor 3 海平面 250 tf、1,525 kg、RVac 3 275 tf，與 SpaceX 2026-05-12 V3 更新一致（Teslarati、Gigazine 引述）。280 tf／350 s 是 2024 年的目標值。

## P3-2 門檻太寬，抓不到回歸
- C27：門檻 0.5%，實際 6e−6。C09：門檻 1e−3，實際 6e−5。
- 要做的事：在規格門檻旁邊再加一個回歸門檻，大約是實際值的 10 倍。

## P3-3 沒有負責人的未決事項
- C61 標示 Bond 沉降門檻「需來源」（±20% 會讓結果變 ±20%），但沒有任何 checkpoint 負責處理。
- 要做的事：併入 C62，或找文獻來源。

## 這次沒有發現問題的部分
C04–C11、C14–C16、C18–C22、C24、C30、C42、C45、C48、C53、C54、C56、C59、C60：門檻都是事先設定，也有反例或獨立方法佐證。C30 和 C13 修改的是測試裡的錯誤，門檻沒有更動，做法正確。
