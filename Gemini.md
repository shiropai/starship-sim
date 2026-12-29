# Gemini 派工登記簿

這份檔案是 Claude（派工）、Gemini（執行）與監督端（審查）共用的唯一派工紀錄。給 Gemini 的完整指示在 [docs/gemini/PROMPT.md](docs/gemini/PROMPT.md)。

## ⛔ 禁令：不要讀 Flight 16 的時間軸與遙測（2026-12-22 起）

Flight 16 已在台灣時間 2026-12-22 早上升空，監督端把它留作盲測。**模型、輸入、門檻與預測值全部先提交到 main、並由監督端公告解除之前，任何人都不得讀取、搜尋、記錄或引用 Flight 16 的時間軸與遙測**，包括直播畫面、官方頁面、新聞、維基與論壇上的速度、高度、事件時刻與落點。

- 只有監督端指定的人，在需要確認引擎是否正常時才可以看直播的引擎圖示；速度與高度在同一個畫面，所以要先用固定座標把畫面裁成只剩引擎圖示再看，截圖也只存裁過的，不記速度、高度與時刻。Duet 與 Gemini 都不做這件事。
- 查其他航次的資料時，如果意外看到 Flight 16 的數字，不要寫進任何檔案，也不要寫出數字，只在 PR 說明「看到了哪一類資料、在哪個網頁」，由監督端判斷盲測是否還成立。

## 流程

Gemini 只在 GitHub 上工作，不碰 Nicholas 的桌面。每件派工用自己的分支與 PR，Gemini 永遠不直接推 main，所以不會和製作端在 main 的推送衝突。

1. **派工（Claude 規格端）**：在 main 的派工表新增一列，狀態寫「已派發」，寫清楚範圍、交付檔路徑與通過條件。
2. **執行（Gemini）**：從最新的 main 開分支 `gemini/G-xx`，只在這個分支新增交付檔（`docs/gemini/deliverables/`）。做完開一個 PR 到 main，標題以 `G-xx` 開頭，PR 說明寫回報摘要。Gemini 不改 `Gemini.md`，以免各 PR 互相衝突。
3. **登記（Claude）**：看到 PR 後，在 main 的派工表把狀態改成「Gemini 完成」，把 PR 連結與 Gemini 的摘要填進「Gemini 回報」欄。
4. **審查（監督端）**：狀態改「監督審查中」，審查結果寫在 main 的 `docs/gemini-review/<派工編號>-review-<n>.md`，再改成「通過」或「退回」，並在「監督意見」欄寫一行結論與審查檔路徑。
5. **退回時（Gemini）**：讀 main 上的最新審查檔，在同一個分支修改交付檔，並在交付檔末尾的「## 審查回覆」段逐條回應，推到同一個 PR。Claude 再把狀態改回「Gemini 完成」。
6. **合併與整合（Claude 製作端）**：狀態為「通過」後，由協調端請製作端合併該 PR、拉回 Nicholas 的 Mac，再把數值寫進 `data/`、程式或測試，依原規則打勾，狀態改「已整合」。Gemini 不打勾，也不改 checkpoint 狀態。

狀態只能是：已派發、進行中、Gemini 完成、監督審查中、通過、退回、已整合。（「進行中」由 Claude 在看到 Gemini 開的分支或草稿 PR 時填。）

## 權限

| 角色 | 可以寫的地方 |
| --- | --- |
| Gemini | 自己的 `gemini/G-xx` 分支上、`docs/gemini/deliverables/` 內自己的交付檔；對 main 的 PR |
| 監督端 | main 的 `docs/gemini-review/`；派工表的「狀態」與「監督意見」欄 |
| Claude | main 上的其他所有檔案（規格、資料、程式、測試、CHECKPOINTS.md）；派工表新增列與「Gemini 回報」欄；合併通過的 PR |

Gemini 不得直接推 main，不得修改 `Gemini.md`、`core/`、`web/`、`data/`、`tests/`、`tools/`、`docs/SPEC.md`、`docs/CHECKPOINTS.md`、`docs/reviews/`、`docs/gemini-review/`、README 與 CI 設定。

## 外包範圍分析（規格 rev 363 §16.9，共 140 個 CH）

外包的原則：只外包**查證、一手來源與文獻蒐集**，以及**以照片比對 3D 外觀的獨立稽核**。所有改核心程式、資料檔、測試與 3D 製作的工作都留在 Claude 製作端。外包的是 CH 的「研究部分」，CH 本身的打勾仍由製作端在整合並通過 CI 後負責。

### 使用交件前必看：第 9 輪的數值更正（2026-12-22）

以監督審查為準，交件原文不改。詳見 `docs/reviews/review-2026-12-22-round9.md` 第 3 節與各自的審查檔。

| 交件 | CH | 更正 |
| --- | --- | --- |
| G-25 | C23、C57 | 「增密 10–12 %」不能套到甲烷（最多 6.9 %），只作定性佐證 |
| G-27 | C31、C34、C35 | `vehicle.yaml` 的 Flight 7 有 6 筆實測值誤標 `planned: true`，由製作端更正並加測試；計畫值不得當驗證目標 |
| G-28 | C132 | AETB-8、TUFI 導熱係數查明前不得使用，主類比用 LI-900 |
| G-29 | C133 | 致動器「ωn = 2π·f_bw」不成立，f_n 用 3.1–3.5 Hz |
| G-30 | C127 | SP-8072 的 0.005 是機械功率的 1.0 %，不是 0.5 %；103 MN 不是 V3 推力，V3 為 80.8 MN |
| G-31 | C126 | Mie 吸收用 0.444×10⁻⁶，不是 4.40×10⁻⁶；霾量由 AERONET 的光學厚度反推 |

### 不外包

- 核心程式與測試：C88–C95、C104–C107、C109–C113、C128、C129、C131–C139、C93。
- 3D 製作與渲染：C63、C72、C120–C127 的建模本身、C38、C39。
- 需要量測工具鏈的工作：C77（影片逐格量測）、C96 的時鐘偵測。
- 最終驗收：C31、C33–C36、C43、C115–C119。
- 規格、CHECKPOINTS.md 與打勾：由 Claude 與監督端負責。

## 派工表

40 件的交付檔都已合併，沒有進行中的派工。已整合的 20 件在 [docs/gemini/ARCHIVE.md](docs/gemini/ARCHIVE.md)。下表 20 件是「通過」：還沒寫進 `data/`、程式或測試，要用時先整合，不得當成已整合的依據。G-11、G-13、G-23、G-40 在儲存庫有提到，但都只是說明或交叉比對，數值沒有寫進去。整合後寫明用在哪裡，整列原樣搬到封存檔。

| 派工編號 | CH | 派工內容 | 交付檔 | 狀態 | Gemini 回報 | 監督意見 |
| --- | --- | --- | --- | --- | --- | --- |
| G-11 | C64 | 五組 3D 資產（Super Heavy V3、Ship V3、Raptor 3 與 RVac 3、發射塔與發射台、捕捉臂與滑車）的外觀細節清單：依公開照片逐項列出看得到的細節（例如格柵翼、熱分離環開孔、管線槽、焊縫、隔熱瓦分區、襟翼鉸鏈、X 型斜撐），每項附照片網址、拍攝時間與照片中的位置。通過條件：每組資產至少 4 張參考照片（側面、底部或引擎艙、近景、官方直播），每個細節至少一張照片可見；repo 只存網址與文字，不存第三方照片（裁定 21 第 5 點） | `docs/gemini/deliverables/G-11_C64_detail_list.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-11-review-1.md |
| G-13 | C126 | 地球外觀開源資料的授權與規格查證（Nicholas 12/8 要求用開源地球 3D 模型，規格 rev 365 C126）：(1) NASA「Earth 3D Model」Earth_1_12756.glb 與「Earth with Clouds」EarthClouds_1_12756.glb 的授權（NASA 媒體使用規範是否適用）、貼圖解析度與底圖來源；(2) NASA Blue Marble Next Generation 的使用條款與正式 credit 寫法；(3) Copernicus DEM GLO-30 授權條款原文與 Starbase（約 25.99°N, 97.15°W）所在圖塊是否在 Public 版；(4) GEBCO 最新網格、NASA Black Marble 夜間燈光、雲層圖的授權、版本與下載網址；(5) 另找至少兩個開源地球模型或貼圖作參考。通過條件：每項附授權原文摘錄與網址；授權不明的標【找不到】並寫 search_log | `docs/gemini/deliverables/G-13_C126_earth_sources.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；後續項目見 docs/gemini-review/G-13-review-1.md |
| G-16 | C127 | 為 Duet D-36（噴流馬赫盤）與 D-89 提供來源：(1) 取得 Crist, S., Sherman, P. M. & Glass, D. R. (1966), "Study of the highly underexpanded sonic jet", AIAA Journal 4(1)，或 Ashkenas, H. & Sherman, F. S. (1966)（Rarefied Gas Dynamics 第 4 屆會議論文集）的原文，摘錄馬赫盤位置關聯式（常數是 0.67 或其他值）、適用的壓力比與 γ 範圍，以及作者自述的資料散布（附頁碼與圖號）；(2) 找燃氣 γ 不是 1.4（例如火箭排氣、γ 約 1.2）的欠膨脹噴流馬赫盤量測數據，附條件與頁碼。通過條件：每項附原文摘錄、版本、頁碼與網址；讀不到的標【找不到】並寫 search_log；不得把二手重述當原文 | `docs/gemini/deliverables/G-16_C127_mach_disk.md` | 通過 | | 審查 1：通過，12/18 已合併，待整合；第 5 項改標【二手】；D-36 改用一手 0.67。見 docs/gemini-review/G-16-review-1.md |
| G-21 | C44 | C44 第 3 部分（授權條款）。優先序最低，排在其他派工之後。讀 A 類每個來源（repo 或網頁實際存放、轉發或渲染其檔案的來源，例如 DEM 柵格、AWS 開放資料、ICGEM 重力模型、PROJ 網格、NRLMSISE 輸出、IERS 與 CelesTrak 資料檔、NASA 地球模型、Flickr 與 CC 影像；完整清單以 D-107 的 licence_facts_scan 報告為準，報告未合併前先依 data/reference/licenses.yaml 的「待查證」條目判斷）的授權或使用條款頁，以及 FAA、NASA（含 4 筆沒有 determination 的 NTRS 紀錄）與 NIST 的網站政策。每筆記錄條款網址、相關條文原句、讀取日期、對本專案用途（公開網頁，存放或渲染該資料）的結論。只用一手頁面，憑記憶的授權不算；讀不到的標【找不到】並附 search_log；不得把第三方檔案放進 repo。通過條件：每個 A 類來源與三個機構政策都有條款網址、原句與日期，或【找不到】加 search_log | `docs/gemini/deliverables/G-21_C44_licence_terms.md` | 通過 | [PR #111](https://github.com/shiropai/starship-sim/pull/111) | 審查 1：條款查證齊全；CelesTrak 無再散布條款，建議改用 GFZ 合併檔（CC BY 4.0，不取太陽黑子數）；NRLMSISE 檔頭由製作端確認。12/22 已合併，待整合。見 docs/gemini-review/G-21-review-1.md |
| G-23 | C77、C32 | 塔臂（筷子）資料補全：`data/tower.yaml` 13 個 unverified 值（張開角、最大偏航角速率、致動延遲、阻尼、合攏容差、逾時、commit margin、硬撞擊速度、接近時間、臂軌與承接銷摩擦係數）。查 SpaceX 與 Starbase 的專利（Google Patents、USPTO）、FAA 文件、官方影片與直播（只列影片網址與夾臂動作的時間戳，供製作端逐格量測，不自己量）；摩擦係數與液壓致動器反應時間可找工程手冊的類比值（附書名、版次、頁碼，標【類比】並寫相似性理由）。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-23_C77_tower_arms.md` | 通過 | [PR #113](https://github.com/shiropai/starship-sim/pull/113) | 審查 1：11 項找不到成立；閥門響應只當下界；影片清單只有 Pad 1，C77 應優先量 Flight 15（Pad 2）〔監督 12/22-g 改為只量 Flight 5、7（Pad 1）〕。12/22 已合併，待整合。見 docs/gemini-review/G-23-review-1.md |
| G-24 | C101 | 氣動類比補全：(1) `data/aero_analogs.yaml` 稀薄流橋接式的 Shuttle 常數 a1、a2，原始文獻 Blanchard & Buck 1986（NTRS 19860039292 無 PDF），找引用並列出這兩個常數的其他論文（附頁碼與原文）；(2) 上升段絕對氣動係數：Ares I 與 SLS 的公開版已移除絕對值（G-05），改找 Saturn V、Saturn IB 或 Ares I-X 飛行後重建等公開了絕對 C_A、C_N 對馬赫數的 NASA 報告（附圖表號、頁碼、適用馬赫數與攻角）。不重查 G-05 與 G-17 已交的來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-24_C101_aero_analogs.md` | 通過 | [PR #114](https://github.com/shiropai/starship-sim/pull/114) | 審查 1：a1、a2 兩端驗算相符；Saturn V 讀圖自洽，但入庫前要像素級數位化並對 57 % 檢查點；只用前體 C_Af。12/22 已合併，待整合。見 docs/gemini-review/G-24-review-1.md |
| G-25 | C23、C57、C61 | 推進劑入口溫度（C23、C57、C61 待補依據的原因）：Starship 加注時 LOX 與液態甲烷的過冷溫度或密度（SpaceX 官方說法、FAA 文件中的推進劑廠與過冷器描述、直播口述）。G-04 已交的是 SSME 與 RD-170 的類比值，本件只找 Starship 或 Raptor 本身的值；只找到類比時寫明，不重複 G-04。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-25_C23_propellant_temperature.md` | 通過 | [PR #116](https://github.com/shiropai/starship-sim/pull/116) | 審查 1：找不到成立，維持 G-04 類比；CoolProp 核對：甲烷最多增密 6.9 %，「10–12 %」不能套到甲烷。12/22 已合併，待整合。見 docs/gemini-review/G-25-review-1.md |
| G-26 | C99、C75 | Raptor 3 未公開值：海平面比衝、燃燒室壓力，以及預燃室與渦輪入口溫度的上限（富燃與富氧兩側）。官方沒有的可以列 Musk 貼文與訪談（標【非正規】）；溫度上限可另列全流量分級燃燒或同類引擎（SSME 預燃室、RD-180 富氧渦輪）的文獻類比值，標【類比】。G-04 已交的泵出口壓力、Pc、渦輪壓比與效率不重查。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源（Musk 貼文、訪談、媒體、愛好者量測）可以列，但必須標【非正規】並寫明出處；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-26_C99_raptor3_unpublished.md` | 通過 | [PR #115](https://github.com/shiropai/starship-sim/pull/115) | 審查 1：4 項找不到成立；350 bar 是 2023 試車值；溫度類比只列報告對照，不當門檻（裁定 26）。12/22 已合併，待整合。見 docs/gemini-review/G-26-review-1.md |
| G-28 | C132 | TPS 物性與試驗資料：Starship 隔熱瓦的材料與結構（瓦片材質、厚度、塗層、背襯或燒蝕備援層、瓦縫寬度；SpaceX 官方說法或【非正規】），以及可當類比的 Shuttle 瓦材（LI-900、LI-2200、AETB、TUFI、RCG 塗層）的熱傳導率、比熱、密度、放射率隨溫度的表（NASA TPSX 或 NASA 報告，附表號、頁碼、溫度範圍）。另找可供 C132 比對的公開電弧風洞或飛行熱滲入試驗（附試驗條件與量測位置）。不重查 G-07、G-08、G-15 已交的加熱率來源。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-28_C132_tps_properties.md` | 通過 | [PR #119](https://github.com/shiropai/starship-sim/pull/119) | 審查 1：LI-900／LI-2200 可用；AETB-8 導熱係數兩份來源差 2.3 倍（0.284 對約 0.65），TUFI 差 2 倍，查明前不得使用。12/22 已合併，待整合。見 docs/gemini-review/G-28-review-1.md |
| G-29 | C133 | TVC 與熄火：Raptor 的擺動角範圍、擺動角速率與致動器形式（SpaceX 說法為電動 TVC，查一手或【非正規】來源）；可當類比、公開了頻寬與速率的電動機械 TVC 致動器規格（例如 Vega 或其他運載器的 EMA 論文，附頁碼）；引擎熄火時推力衰減的時間常數或曲線（同類液體引擎的公開關機瞬態，附圖號）。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-29_C133_tvc_shutdown.md` | 通過 | [PR #117](https://github.com/shiropai/starship-sim/pull/117) | 審查 1：C133 須用 f_n = 3.1–3.5 Hz（由 −3 dB 頻寬換算，重現 1 Hz 延遲 20–25°），不可直接用 4 Hz；熄火推力用查表。12/22 已合併，待整合。見 docs/gemini-review/G-29-review-1.md |
| G-31 | C126 | 環境渲染的物理參數：(1) 大氣散射的 Rayleigh 與 Mie 係數、尺度高度、臭氧吸收（一手來源如 Bruneton & Neyret 2008、Hillaire 2020，附式號與頁碼）；(2) Brownsville 或最近站點的氣溶膠光學厚度（AERONET 等公開資料，附站名、資料版本與授權條款）；(3) 太陽位置演算法（NREL SPA 文件與精度）；(4) 墨西哥灣海面反照率與粗糙度的文獻值。只交來源與數值，不下載柵格或影像進 repo；授權寫清楚，供 C44 的授權登記使用。通過條件：每個值附文件或頁面網址、頁碼或時間戳、原文摘錄與讀取日期；非官方來源可以列，但必須標【非正規】並寫明出處；類比值標【類比】並寫相似性理由；找不到的寫【找不到】與 search_log；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-31_C126_environment_rendering.md` | 通過 | [PR #126](https://github.com/shiropai/starship-sim/pull/126) | 審查 1：Hillaire 表 1 的 Mie 吸收 4.40e-6 不可用，依作者程式改 0.444e-6；霾量要由 AERONET 光學厚度反推；spa.c 不得入 repo。12/22 已合併，待整合。見 docs/gemini-review/G-31-review-1.md |
| G-32 | C132 | 查明 AETB-8 與 TUFI 導熱係數的原始出處。Myers 2000（表 22、24）與 TPSX（表 A-2）差約 2 倍：AETB-8 在 1783 K、1 atm 為 0.284 對約 0.65 W/(m·K)；TUFI 為 0.574 對 1.13–1.22 W/(m·K)，而且 TPSX 自標 predicted，數值又與 RCG 完全相同。找出 TPSX 這兩筆引用的原始文件、量測方法（方向、壓力、氣體、試片密度）與修訂紀錄，說明差異原因；另找第三份獨立來源比對。先讀 `docs/gemini-review/G-28-review-1.md`。通過條件：每個值附文件、表號、頁碼、原文摘錄、單位換算與讀取日期；查不到原因就寫【找不到】與 search_log，不得自行挑一組 | `docs/gemini/deliverables/G-32_C132_aetb8_tufi_conductivity.md` | 通過 | [PR #157](https://github.com/shiropai/starship-sim/pull/157)；經整合分支 [PR #164](https://github.com/shiropai/starship-sim/pull/164) 合併 | 審查 1：通過；兩組數值仍不得直接採用。12/25 已合併，待整合。見 docs/gemini-review/G-32-review-1.md |
| G-33 | C46、C84 | 找 RVac 2（Raptor 2 真空版，Block 2 Ship 使用，真空推力 258 tf）的噴嘴出口直徑或面積比。模型只用推力校準，隱含面積比 118.4、直徑 2.41 m，需要獨立出處核對。查 SpaceX 官方頁與歷史存檔（注意各版載具頁的日期，頁面標示的是哪一代）、官方影片與簡報、FAA 文件、Musk 貼文與訪談。官方現行載具頁的 2.3 m 沒有標版本，不得直接當成 RVac 2 的值；若找到能證明版本的證據（例如 V2 時期的頁面存檔），附存檔網址與日期。2.3 m 與 2.41 m 都不是要湊的目標，查到什麼寫什麼。照片估計要標【依照片估計】並附比例尺與不確定度。通過條件：每個值附頁面網址、頁碼或時間戳、原文摘錄、讀取日期與所屬引擎版本；非官方來源標【非正規】；找不到就寫【找不到】與 search_log | `docs/gemini/deliverables/G-33_C46_rvac2_exit_diameter.md` | 通過 | [PR #156](https://github.com/shiropai/starship-sim/pull/156)；經整合分支 [PR #164](https://github.com/shiropai/starship-sim/pull/164) 合併 | 審查 1：通過；2.3 m 使用前先看過存檔頁，面積比不改。12/25 已合併，待整合。見 docs/gemini-review/G-33-review-1.md |
| G-40 | C107 | **每份先只看封面與第 2 頁的散布聲明，寫限美國政府機構或列密等的，就關掉、只留標題，不要往下讀。DTIC 那三份不能先假設是公開的。** 襟翼與鼻錐的直接量測，高超音速與低速段（監督裁定 49 第 5、8 節；三方搜尋裡的 Gemini 那一方）：(1) 後襟翼或機身襟翼在馬赫 5 以上、攻角 30° 以上的力或力矩增量，要有轉角與外形尺寸，至少查太空梭襟副翼與機身襟翼、升力體（含 HL-20）、翼身組合體；(2) 鈍頭錐或尖拱加圓柱，馬赫 5 以上、攻角 30° 以上的俯仰力矩或壓力中心；(3) 馬赫 0.2–2.0、攻角 60–90°，長筒機身加襟翼或短翼的力與力矩增量（監督裁定 83、88；這是三方查找之一，低速段的推論值要等它回來、監督端確認後才產生）。每筆附報告編號、頁碼、馬赫、攻角、轉角、參考長度與力矩參考點，標 `analog`；CFD 結果另列，不算量測。每次搜尋寫日期、來源、關鍵字與結果；打不開的寫「未讀」，不算找不到。不得用 Flight 8、11、13、15、16 的資料。只記有沒有這份量測、在哪一頁、外形與條件、自述誤差，不要抄係數的數值，也不要寫計算和量測差多少（裁定 49：名單與點凍結後才讀數，由製作端讀）。不要搜尋 Starship 飛行新聞，只查風洞與太空梭類的報告。從一開始就記逐字的查詢字串與結果數。優先試這幾份前兩位打不開的：AEDC-TR-73-2 高超音速升力體（AD0756499）、AGARD Aerodynamic Characteristics of Controls（ADA079292）、鈍錐側面襟翼（Springer 10.1134/S0015462807010139）、圓柱自由飛（Seltner 等 2021，10.1007/s00348-021-03269-6）、AFATL 鼻錐加圓柱（AD0742232）、尖拱圓柱受力與力矩（ResearchGate 290548906）、AIAA 83-0213 全文、IXV 力與力矩試驗全文（10.1007/s00193-011-0326-y）。低速段另請試讀規格端打不開的四份（監督裁定 91），順序在上面幾份之後：ADA054349、ADA070250（AFFDL-TR-76-55）、ADA318705、DMS-DR-1177 第 1 冊（NTRS 19720005229）。仍打不開的逐份列「未讀」。封面標示限制散布的報告不要讀。先讀既有紀錄，不重查同一個來源：`docs/findings/C107_coefficient_tables_method.md` 第 7 節（製作端）與 `docs/findings/C107_second_search_log.md`（規格端）。用不同的來源或關鍵字；兩份紀錄裡註明「只留標題」的報告不要開。通過條件：每筆寫明有沒有這份量測、頁碼、外形、條件與讀取日期，**交付檔的「數值」欄一律寫「不抄」**；只看到摘要的寫「未讀」；search_log 記逐字的查詢字串、日期與結果數；不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-40_C107_flap_nose_measurements.md` | 通過 | [PR #177](https://github.com/shiropai/starship-sim/pull/177) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-40-review-1.md |
| G-39 | C32、C77、C90 | 塔臂控制用的三個類比，併成一件（監督裁定 34、35）：(1) 電動整機的反應時間，含馬達、減速與大慣量負載，至少兩個系統；(2) 感測週期；(3) 角度感測誤差。每筆附頁碼、負載大小與量測條件，標 `analog`。只給電動的 Pad 2 用；單一閥門或馬達的時間、加速時間都不能當整機反應時間。側向間隙由我們的幾何模型算，不查。先讀既有紀錄，不重查同一個來源：`docs/gemini/deliverables/G-23_C77_tower_arms.md`、`data/reference/pad2_arms/`、裁定 34 與 35。已知：G-23 只有液壓閥本體 0.009–0.25 s，只給液壓的 Pad 1，而且是下界，整臂的反應時間沒有找到；土星五號擺臂與起重機的資料是整段轉動時間或加速時間，都不是反應時間，不要重查。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-39_C32_arm_control_analogs.md` | 通過 | [PR #176](https://github.com/shiropai/starship-sim/pull/176) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-39-review-1.md |
| G-34 | C111、C135 | 格柵翼鉸鏈力矩的量測值；跨音速阻塞的馬赫範圍與法向力損失。先開 OSTI 1146211 與 DTIC 報告（Duet 沒讀到）。先讀既有紀錄，不重查同一個來源：`data/reference/c111/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-34_C111_grid_fin_hinge.md` | 通過 | [PR #178](https://github.com/shiropai/starship-sim/pull/178) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-34-review-1.md |
| G-36 | C131 | Deere 2011 轉引的羽流誘導分離飛行數據原始報告（AS-506 飛行評估報告）。NTRS 三種查法都找不到，直接換來源找，不重查 NTRS。先讀既有紀錄，不重查同一個來源：`data/reference/c131/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-36_C131_plume_induced_separation.md` | 通過 | [PR #180](https://github.com/shiropai/starship-sim/pull/180) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-36-review-1.md |
| G-35 | C134 | LOX 或液態甲烷供應管的穩態摩擦壓降量測表（NBS 9264 只有曲線）。先讀既有紀錄，不重查同一個來源：`data/reference/c134/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-35_C134_feedline_pressure_drop.md` | 通過 | [PR #179](https://github.com/shiropai/starship-sim/pull/179) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-35-review-1.md |
| G-38 | C110 | 核對 SP-106 圖表轉引的原始晃動試驗報告。先讀既有紀錄，不重查同一個來源：`data/reference/slosh/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-38_C110_slosh_original_reports.md` | 通過 | [PR #182](https://github.com/shiropai/starship-sim/pull/182) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-38-review-1.md |
| G-37 | C106 | SLS 第一彎曲模態的絕對頻率與阻尼。已有 Saturn V AS-503 可當類比，沒有也不擋。先讀既有紀錄，不重查同一個來源：`data/reference/c106/`。通過條件：每個值附文件、頁碼（或表號、圖號）、原文摘錄與讀取日期；類比值標【類比】並寫相似性理由；非官方來源標【非正規】；只看到摘要或搜尋結果的寫「未讀」，不算讀過，也不算找不到；找不到的寫【找不到】與 search_log（逐字的查詢字串、日期、結果數）；不得給沒有來源的數字，不得把第三方檔案放進 repo | `docs/gemini/deliverables/G-37_C106_sls_bending_mode.md` | 通過 | [PR #181](https://github.com/shiropai/starship-sim/pull/181) | 審查 1：通過，照更正入庫。見 docs/gemini-review/G-37-review-1.md |
