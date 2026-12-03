# 程式審查 5：R4 修正、C86、S7-1 第 4 項（8e51441、62df4c8、8555edb，基準 69d3425，2026-12-04）

審查者：測試監督執行緒（管理者）。
結論：R4-1～R4-4 都已修好，C86 的規則骨架也正確。實際執行全部 TS 測試，103 項通過；C42 這個測試檔沒有執行，因為本機沒有先建置 WASM，屬環境因素，不是程式錯誤。

有兩項需修正：

- C86 的 search_log 是同一段套用到 31 筆值，而且文中自己寫「NTRS 與 AIAA 尚未搜尋」，不符合規則 7 的「真的找不到」。
- 新增的來源編號 S11、S12 與規格書的 [S11]、[S12] 撞號。

## R5-1（需修正）：31 筆 unofficial 值共用一段 search_log，且承認沒查完

data/vehicle.yaml 的 31 筆 unofficial 值（例如 super_heavy.engine_count、diameter、ship.flap_count），search_log 全是同一段文字，內容寫「NTRS and AIAA not yet searched for this value (C86 follow-up)」。規則 7 要求「真的找不到」才能用 unofficial，所以這 31 筆目前不合格。

另外，引擎數 33、直徑 9 m、高度、推進劑量這類數字，SpaceX 官方的 Starship 載具頁與 FAA 的 Starship 環境評估文件（Starbase、KSC LC-39A、CCSFS SLC-37）很可能就有，屬一手來源，search_log 卻都沒有列。

請：

1. 每筆值寫自己的 search_log，列出實際查過的頁面或文件與日期。至少要查 SpaceX Starship 載具頁、FAA 的 Starship 環境評估文件、NTRS、AIAA。查到的改為 sourced。
2. auditParams 對含「not yet searched」「未查」等字樣的 search_log 判失敗；同一段文字被多筆值共用時發出警告。
3. 同時補上 S10-1 要求的推導值：助推器海平面推力 Block 2 為 33 × raptor2.thrust_sl、Block 3 為 33 × raptor3.thrust_sl，標 derived，輸入是 S3a。現在的 max_thrust_block2／block3 仍是維基百科值，請改名為比對用，或移除。

## R5-2（需修正）：來源編號 S11、S12 與規格書撞號

8555edb 在 vehicle.yaml 新增 S11 = SpaceX Flight 12 頁、S12 = SpaceX Flight 13 頁。但規格書 §1 已經用 [S11] 指 Flight 10、[S12] 指 Flight 8，§16.6 的 A2、A3、A4 都引用它們。同一個編號在兩處指不同來源，追溯會錯。

請：

1. 把 vehicle.yaml 的這兩筆改為新編號（例如 S13、S14），或由規格書改號，兩邊一致即可。
2. 新增測試：docs/SPEC.md 中出現的每個 [Sx]，都必須存在於 vehicle.yaml 的 sources，而且網址相同。

## 小修（累積到下一批）

- C73 的常數掃描只抓浮點數。core/src/gnc/entry.rs 的 `iyd: 172`（年中日數，屬物理選擇）是整數，沒被列出。請把出現在物理輸入結構中的整數也列入掃描，或在 code_constants.yaml 手動列出，歸到 C76。
- code_constants.yaml 的 2300.0（管流轉捩雷諾數）標 sourced，但 ref 只寫「標準教科書值」。請寫出具體書名與頁碼，或改為 pending C80。
- C86 判斷「哪個 checkpoint 用到旗標值」，是在測試原始碼裡搜尋參數路徑字串。透過核心載入 yaml、間接用到的值找不到。請改由核心載入器記錄實際讀取的參數路徑，或在 C83 建立參數集時一併處理。

## 已確認

- R4-1：raptor3.l1 的 throat_radius、nozzle_area_ratio、cstar_efficiency 改為 analog，Pc 與 RVac 面積比指向它們。推進劑入口溫度改為 unverified 參數。敏感度（CoolProp + Cantera，從沸點到三相點）顯示理想 c* 變化 −0.20%，遠小於 3%，所以 C26 維持打勾，C23、C57 改為待補依據，判定合理。程式常數掃描與 code_constants.yaml 已建立，tower supervisor 與 NRLMSISE 輸入的寫死值都標 pending C77／C76。
- R4-2：依賴 unverified 輸入的校準值或推導值，必須列出 pending_checkpoints；assumptions 只寫路徑，不寫數字。
- R4-3：flip_miss 改為 physical unverified；CEA 表格定義域改為 numerical；numerical design 都附 evidence。
- R4-4：secondary_only.json 不存在時，測試會失敗。
- C86：缺 sources、retrieved 或 search_log 的 unofficial 值，以及缺 method、derived_from 或 search_log 的 simulated 值都會被擋下；標記會沿 derived_from、depends_on 傳遞；C52 擋下以 simulated 當驗證參考，也擋下以 unofficial 做有門檻的驗證（有反例）；flagged_values.json 與畫面清單一致。
- S7-1 第 4 項：Flight 12、13 改用 SpaceX 官方頁（primary）；Flight 12 的故障資料只報告。
