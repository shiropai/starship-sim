# G-37：C106 SLS 第一彎曲模態的絕對頻率與阻尼

派工日期：2026-12-27　完成日期：2026-12-27

## 摘要

共 7 筆：找到一手 5 筆（SLS Block 1／Artemis I 升空名義有限元素模型第一俯仰彎曲模態頻率 `1.38 Hz`、IMT 地面對應候選模態 Mode 12 頻率 `1.22 Hz`、第一俯仰／偏航彎曲模態對之試驗至飛行頻率不確定度邊界 `9%`、上升段飛行控制彎曲濾波器設計假設之結構黏性阻尼比上限 `≤ 0.5%`，以及升空前耦合負載分析自由—自由模態阻尼比 `1%`，均出自 NASA NTRS 公開一手技術報告全文），非正規 0 筆，類比 0 筆，推導 0 筆，找不到 2 筆（Artemis I IMT 與飛行實測之 SLS 第一彎曲模態絕對頻率［含 Max-Q／MECO 與偏航平面］，以及 IMT／飛行實測之結構阻尼比；NASA 公開論文因 ITAR／出口管制僅公布正規化頻率或模型—試驗百分比誤差）。

## 結果

| # | 參數（repo 內路徑） | 構型 | 數值 | 單位 | 標註 | 來源等級 | 引用（標題、單位、日期、網址） | 頁碼／時間戳 | 原文摘錄 | 存取日期 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS 升空第一俯仰彎曲模態固有頻率，名義模型 Mode 91） | SLS Block 1（Artemis I，升空飛行組態名義 FEM，Mode 91；屬模型名義值，非實測值） | 1.38 | Hz | 一手 | primary | The Flight Dynamics Risk Assessment of Artemis I, Eric C. Stewart, Ivan Bertaska, Q. H. Zuo, Scott Swatzell, Steven R. Hahn, Thomas G. Howsman（NASA Marshall Space Flight Center / Dynamic Concepts, Inc.）, 2021-09-01（NTRS `20210016255`）, https://ntrs.nasa.gov/citations/20210016255 （PDF: https://ntrs.nasa.gov/api/citations/20210016255/downloads/FlightDynamicsRiskAssessment_SciTech_abstract.pdf） | Sec. II.C, p. 4 of 8（PDF 第 4 頁） | "The liftoff mode of concern is mode 91 at 1.38Hz – the first pitch bending mode of the model." / "The natural frequency of mode 91 using the nominal values of the parameters is 1.38 Hz, so the requirement will be set at .97*1.38 = 1.34 Hz." | 2026-12-27 |
| 2 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS IMT 地面組態對應第一俯仰彎曲之候選模態頻率，名義模型 Mode 12） | SLS Block 1（Artemis I，IMT 地面組態名義 FEM；Mode 12 為對應升空 Mode 91 之最佳配對，同節其餘候選 Mode 15／16／19 為 `1.45`／`1.46`／`1.92 Hz`；亦與定稿 `20210024640` p. 8 所列目標模態頻帶 `1.2–3.0 Hz` 一致） | 1.22（同組候選 Mode 15／16／19：`1.45`、`1.46`、`1.92`） | Hz | 一手 | primary | The Flight Dynamics Risk Assessment of Artemis I, Eric C. Stewart, Ivan Bertaska, Q. H. Zuo, Scott Swatzell, Steven R. Hahn, Thomas G. Howsman（NASA Marshall Space Flight Center / Dynamic Concepts, Inc.）, 2021-09-01（NTRS `20210016255`）, https://ntrs.nasa.gov/citations/20210016255 | Sec. II.C, p. 4 of 8（PDF 第 4 頁） | "The IMT candidate modes are 12, 15, 16, and 19 at 1.22Hz, 1.45Hz, 1.46Hz, and 1.92Hz, respectively. Ground mode 12 is the best match to flight mode 91 from the SVD method and it has the best correlation from the Monte Carlo." | 2026-12-27 |
| 3 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS Block 1 第一俯仰／偏航彎曲模態對之試驗至飛行頻率不確定度邊界） | SLS Block 1（Artemis I，俯仰與偏航第一彎曲模態對；同節載明其餘模態不確定度邊界為 `20%`） | 9（最嚴苛為向下偏移 `-9%`，乘數 `0.91`） | % | 一手 | primary | The Flight Dynamics Risk Assessment of Artemis I, Eric C. Stewart et al.（NASA Marshall Space Flight Center / Dynamic Concepts, Inc.）, 2021-09-01（NTRS `20210016255`；2021-12-02 SciTech 定稿 NTRS `20210024640` 同頁一致）, https://ntrs.nasa.gov/citations/20210016255 | Sec. III, p. 5 of 8（PDF 第 5 頁；`20210024640` 同見 p. 5 of 13） | "For the Block 1 vehicle, the test-to-flight frequency variation is expected to be bounded by 9% for the first bending mode pair in pitch and yaw, and 20% for all other modes. Due to the gain stable design, the most stressing uncertainties tend to lie on the low bound of the range (i.e. 9% decrease on the first mode frequency)." | 2026-12-27 |
| 4 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS 上升段飛行控制彎曲濾波器設計假設之彎曲模態黏性阻尼比） | SLS 上升段飛行控制系統設計（所有彎曲模態保守設計假設；非實測阻尼；同檔附錄簡報 PDF 第 24 頁另載一般自動駕駛彎曲濾波器設計假設為 `0.5%–1.0%`，而 2023 年 SLS TVC 控制結構交互作用論文 NTRS `20230000427` PDF 第 10 頁亦採保守對角黏性阻尼比 `ζ_i = 0.005`） | ≤ 0.5（`ζ ≤ 0.005`） | %（臨界阻尼百分比） | 一手 | primary | Space Launch System Ascent Flight Control Design, Jeb S. Orr, John H. Wall, Tannen S. VanZwieten, Charles E. Hall（NASA Marshall Space Flight Center / Jacobs ESSSA / Draper Laboratory）, 2014-01-31（NTRS `20140008731`）, https://ntrs.nasa.gov/citations/20140008731 （PDF: https://ntrs.nasa.gov/api/citations/20140008731/downloads/20140008731.pdf） | Sec. 2.3 Bending Filters, p. 8（PDF 第 8 頁） | "All bending modes are assumed to have a viscous damping ratio not exceeding 0.5% since launch vehicle structural analysis and test has not demonstrated conclusive results supporting damping ratios above this level with flight-like boundary conditions." | 2026-12-27 |
| 5 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS 升空前耦合負載分析自由—自由模態阻尼比） | SLS 升空前耦合負載分析（Prelaunch CLA）自由—自由動態數學模型（DMM，0.1–50 Hz 激振校核；屬模型設定阻尼，非實測值） | 1（`ζ = 0.01`） | %（臨界阻尼百分比） | 一手 | primary | Accelerance Decoupling: An Approach for Removing the Influence of the Test Stand from the Integrated Modal Test, Joel W. Sills Jr., Daniel Kaufman, Arya Majed（NASA Johnson Space Center / Goddard Space Flight Center / Applied Structural Dynamics）, 2022-02-17（NTRS `20210021973`）, https://ntrs.nasa.gov/citations/20210021973 （PDF: https://ntrs.nasa.gov/api/citations/20210021973/downloads/IMAC%20AD%20Full%20Paper_FINAL1003.pdf） | Receptance Coupling - Checkouts, PDF 第 6 頁 | "A set of input forcing function with a constant amplitude equal to 100 lbs. in X, Y, and Z SLS over a frequency range of 0.1 to 50 Hz drove the coupled system at the forward (FWD) solid rocket booster (SRB) attach location. Modal damping of 1% was applied to all free-free modes." | 2026-12-27 |
| 6 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS Block 1／Artemis I IMT 與飛行實測第一彎曲模態絕對頻率，含 Max-Q／MECO 與偏航平面） | SLS Block 1（Artemis I，IMT 地面實測與升空飛行實測：升空／Max-Q／MECO、俯仰與偏航平面） | — | Hz | 【找不到】 | none | 詳見 `search_log`（公開之 Artemis I IMT、動態移運／WDR 運作模態分析與飛行控制／負載論文受 ITAR／出口管制限制，僅釋出正規化頻率或百分比誤差；例如 NTRS `20140011904` PDF 第 2 頁明載為符合 ITAR 而移除座標軸標籤，NTRS `20210024640` 定稿亦將初版 `20210016255` 之 `1.38 Hz`／`1.22 Hz` 改為正規化比率；另有數筆無 PDF 紀錄標註為「未讀」） | — | — | 2026-12-27 |
| 7 | `data/reference/c106/sources.yaml`（`sls_first_bending_absolute`：SLS Block 1／Artemis I IMT 或飛行實測第一彎曲模態結構阻尼比） | SLS Block 1（Artemis I，IMT 地面實測與升空飛行實測） | — | % | 【找不到】 | none | 詳見 `search_log`（公開 NASA 技術報告僅釋出飛行控制與耦合負載分析所採之保守設計／建模阻尼比［#4、#5］，未公開 Artemis I IMT 或實際飛行量測之 SLS 第一彎曲模態阻尼比；NTRS `20230018572` 僅列正規化頻率而未列阻尼數值；無 PDF 之紀錄已標註為「未讀」） | — | — | 2026-12-27 |

## search_log

### 0. 既有 repo 紀錄確認（未重查既有來源）
已於 `2026-12-27` 先讀取 `origin/main` 之 `data/reference/c106/sources.yaml` 與 `data/reference/c106/saturn_v_as503_modes.yaml`。既有紀錄中 Duet（`2026-12-16`）已查過並讀取之 SLS 相關 NTRS 來源為：`20230008833`（Artemis I IMT 簡報，僅模型—試驗百分比誤差）、`20230013484`（Artemis I OMA，無頻率與阻尼數值）、`20150023570`（方法論，無數值），以及無 PDF 之 `20240000768`（未讀）。本次未重讀上述 3 份已讀 PDF，改查其餘未檢視之 NASA NTRS、AIAA、IMAC 與公開技術文獻。

### 1. #6（IMT／飛行實測第一彎曲模態絕對頻率）與 #7（IMT／飛行實測結構阻尼比）【找不到】之完整查詢紀錄

#### A. NASA NTRS API（`https://ntrs.nasa.gov/api/citations/search`，存取日期：`2026-12-27`）
- 查詢字串 `"SLS first bending mode"`：總結果數 `0` 筆。
- 查詢字串 `"Space Launch System bending mode frequency"`：總結果數 `12` 筆；篩出 SLS 相關 PDF `20210021973`（已下載全文閱讀，見 #5）、`20210024760`（同題），其餘為 Ares I 或非 SLS 文件。
- 查詢字串 `"Artemis I structural dynamics modal"`：總結果數 `8` 筆；篩出 `20210016255`（已下載全文閱讀，見 #1–#3）、`20210024640`（已下載全文閱讀，確認定稿移除絕對頻率改以正規化比率與 `-3.3%` 表示，另於 PDF 第 8 頁列 `Target modes from 1.2-3.0Hz`）、`20205007004`（已下載全文閱讀，僅列 `0-60 Hz`、ML/CT 模態至 `~7 Hz` 及強耦合 `>0.5 Hz`，無 SLS 單一彎曲模態絕對頻率或阻尼）；`20205003909` 下載回傳 HTTP 404（標註「未讀」）。
- 查詢字串 `"SLS modal damping"`：總結果數 `6` 筆；已下載全文閱讀 `20230000642`（Green Run 熱試車引擎擺動／致動器諧振 `6.75 Hz`、`5.9–8.2 Hz` 與萬向節摩擦阻尼，非全箭第一彎曲模態）；`20205006067` 下載回傳 HTTP 404、`20240000768` 無 PDF（均標註「未讀」）。
- 查詢字串 `"SLS flight control flex body Artemis I"`：總結果數 `0` 筆。
- 查詢字串 `"Space Launch System Integrated Modal Test damping"`：總結果數 `5` 筆；命中 `20230000642`（已讀）、`20200000841`（ML/CT 移運可行性，非全箭）。
- 查詢字串 `"Artemis I post-flight structural dynamics"`：總結果數 `5` 筆；命中 `20210016255`／`20210024640`（已讀），以及 `20230008005`（*Space Launch System Artemis I Ascent Loads Reconstruction Summary*，NTRS 無公開 PDF，標註「未讀」）。
- 查詢字串 `"Artemis I flight control reconstruction"`：總結果數 `2` 筆；`20250000509` 與 `20250000787` 均無公開 PDF（標註「未讀」）。
- 查詢字串 `"Artemis I SLS loads dynamics"`：總結果數 `11` 筆；已下載全文閱讀 `20210025543`（僅列事件頻帶如 Lateral Gust `~0–5 Hz`、Buffet `~0–50 Hz`，無模態頻率／阻尼）、`20260004107`（渦脫落 CLA，僅 `20–30 Hz`，無第一彎曲模態）；`20230007670` 與 `20230008005` 無公開 PDF、`20210025507` 與 `20210016496` 下載 HTTP 404（標註「未讀」）。
- 查詢字串 `"SLS coupled loads analysis damping"`：總結果數 `3` 筆；已下載全文閱讀 `20240003544`（NTRC 載荷分析，表格標註結果均正規化至最大參數，無絕對頻率與阻尼數值）、`20205002708`（僅提 Component Damping 概念，無數值）；`20240003709` 無公開 PDF（標註「未讀」）。
- 查詢字串 `"SLS bending filter"`：總結果數 `0` 筆。
- 查詢字串 `"Space Launch System modal test"`：總結果數 `90` 筆；除既有 `20230008833`／`20230013484` 外，另下載全文閱讀 `20230018572`（2024-01-29 IMAC XLII 論文，*Operational Modal Analysis of the Artemis I Dynamic Rollout Test and Wet Dress Rehearsal*，PDF 第 17 頁僅列以 Mode 1 正規化之頻率 `1.00`、`2.36`、`3.82`、`3.97`、`4.38` 等，且未刊載任何阻尼比數值）。
- 查詢字串 `"Space Launch System structural dynamics Artemis I"`：總結果數 `8` 筆；無新增含絕對頻率／阻尼之可讀 PDF。
- 查詢字串 `"SLS flight control Artemis I"`：總結果數 `17` 筆；已下載全文閱讀 `20250000389`（*Independent Verification and Validation for Artemis I Ascent Integrated Flight Performance Simulation*，全文 45,893 字元中 `Hz`、`damping`、`bending` 均為 0 筆）。
- 查詢字串 `"Artemis I flex body"`：總結果數 `1` 筆（`20090036305`，早期可變質量建模，非 SLS 實測）。
- 查詢字串 `"SLS Block 1 bending mode"`：總結果數 `0` 筆。
- 查詢字串 `"Space Launch System ascent flight control"`：總結果數 `134` 筆；已下載全文閱讀 `20140008731`（見 #4；PDF 第 8 頁載彎曲模態黏性阻尼比設計假設 `≤ 0.5%`，PDF 第 24 頁附錄簡報載 `0.5%–1.0%`；PDF 第 12 頁 Fig. 4 僅列 71.0 s 之控制迴路穩定裕度頻率，未標註第一彎曲模態固有頻率）、`20140007339`（同題摘要）、`20140008747`（AAC 實作，無第一彎曲模態絕對頻率與實測阻尼）。
- 查詢字串 `"Space Launch System bending"`：總結果數 `54` 筆；未見新公開實測絕對頻率。
- 查詢字串 `"SLS coupled loads analysis"`：總結果數 `16` 筆；已下載全文閱讀 `20220008680`（僅提 Component Damping 概念，無數值）。
- 查詢字串 `"Artemis I integrated modal test"`：總結果數 `13` 筆；`20220015593` 下載回傳 HTTP 404（標註「未讀」）。
- 查詢字串 `"Space Launch System structural dynamics"`：總結果數 `224` 筆；已下載全文閱讀 `20140011904`（NASA Langley，2014-01-13，PDF 第 5 頁指稱 Modes 1 與 2 為第一偏航與俯仰彎曲模態，但 PDF 第 2 頁明載 `"Note: the axes labels were taken off some figures to meet International Traffic in Arms Regulations (ITAR) requirements."`，且全文未給出絕對頻率或阻尼）與 `20180001986`（僅討論 `0–50 Hz` 驗證頻帶，無絕對模態頻率或阻尼）。
- 查詢字串 `"SLS Integrated Modal Test"`：總結果數 `26` 筆；已下載全文閱讀 `20205010793`（IMAC 2021，PDF Table 8 列出 IMT 22 個主要目標模態名稱如 `Mode 3: SLS 1st XY Bending`、`Mode 7: SLS 1st XZ Bending`，但未公開任何絕對頻率或阻尼值，僅給出 RMS 頻率不確定度百分比）與 `20200006427`（簡報，僅載 `0.1–50 Hz` 激振範圍與 ML 阻尼 `±10%` 擾動，無絕對頻率）。
- 查詢字串 `"Artemis I pogo"`：總結果數 `4` 筆；`20205003148` 下載 HTTP 404、`20205010603` 無 PDF（標註「未讀」）。
- 查詢字串 `"Space Launch System modal damping"`：總結果數 `19` 筆；除前述 `20205006067`／`20240000768`／`20230000642` 外無新增 SLS 實測阻尼論文。
- 查詢字串 `"Space Launch System flexible body"`：總結果數 `37` 筆；無 SLS 實測絕對頻率或阻尼。
- 查詢字串 `"Artemis I flight control stability"`：總結果數 `8` 筆；已下載全文閱讀 `20140007338`（僅 3,340 字元摘要，無數值）。
- 查詢字串 `"SLS Block 1 structural dynamics"`：總結果數 `12` 筆；已下載全文閱讀 `20230000427`（AAS 2023，PDF 第 10 頁佐證保守對角黏性阻尼比 `ζ_i = 0.005`，見 #4 說明）與 `20240010748`（Block 2 助推器 TVC 伺服彈性濾波器，未給出 Block 1 第一彎曲模態頻率或實測阻尼）；`20210016682` 下載 HTTP 404（標註「未讀」）。

#### B. 網路搜尋（Google Search，存取日期：`2026-12-27`）
- 查詢字串 `"Space Launch System" "first bending mode" Hz`：回傳 `12` 筆結果；多為一般彈性運載火箭（如 Vega、arXiv 通用火箭模型）或機翼論文，無 SLS 實測第一彎曲頻率。
- 查詢字串 `"SLS" "bending mode" "Hz" OR "damping" site:ntrs.nasa.gov`：回傳 `11` 筆結果；多為 HabEx 望遠鏡或其他早期文獻，無 SLS 全箭實測數據。
- 查詢字串 `"Artemis I" "bending mode" frequency OR damping "SLS"`：回傳 `11` 筆結果；命中 SLS 飛行控制摘要、Ares I-X 抖振論文與 NESC 年報，無 SLS 實測頻率或阻尼。
- 查詢字串 `"Space Launch System" "modal damping" OR "structural damping" percent OR "%"`：回傳 `11` 筆結果；命中 J-2X 渦輪葉片阻尼與一般氣動彈性論文，無 SLS 全箭實測阻尼。
- 查詢字串 `"Space Launch System" "bending" "Hz" "Artemis"`：回傳 `12` 筆結果；均為無關之 3D 列印或 Ares I-X 論文。
- 查詢字串 `"Artemis I" "Flight Control" "post-flight" "SLS"`：回傳 `11` 筆結果；命中 Artemis I Press Kit、Reference Guide 與 Orion 軌道控制論文，無 SLS 結構模態數據。
- 查詢字串 `"Artemis I" "coupled loads" OR "structural dynamics" "post-flight"`：回傳 `11` 筆結果；命中 AIAA `2021-0822`（明載 `All data products are representative and do not portray any SLS design qualities or performance`）與 NASA NESC 論文清單（AAS 25-128，即已讀之 `20250000389`），無實測彎曲頻率或阻尼。
- 查詢字串 `"SLS" "first bending" OR "1st bending" "Hz" OR "damping"`：回傳 `11` 筆結果；多為木材阻尼與橋梁文獻，無 SLS 數據。
- 查詢字串 `"Integrated Modal Test" "Artemis I" OR "Space Launch System" damping OR Hz`：回傳 `12` 筆結果；命中 `20230018572`（已讀）、`20210024640`（已讀）與 Joel Sills／James Akers 論文列表，無新增公開實測絕對值。
- 查詢字串 `"Space Launch System" "first bending" OR "1st bending" "rad/s" OR "Hz"`：回傳 `11` 筆結果；命中通用運載火箭與 Vega-C 論文，無 SLS 實測數據。
- 查詢字串 `"Artemis I" "SLS" "structural dynamics" "modal" "damping"`：回傳 `11` 筆結果；命中 James Akers 論文列表與數位孿生論文，無實測阻尼數值。
- 查詢字串 `"Space Launch System" "damping" "0.5%" OR "1%" OR "1.0%" "bending" OR "modal"`：回傳 `11` 筆結果；命中 DLR 通用可回收運載火箭論文（IAC-24）與液體晃動阻尼論文，無 SLS 實測數據。
- 查詢字串 `"Space Launch System Artemis I Ascent Loads Reconstruction Summary"`：回傳 `0` 筆結果（確認 NTRS `20230008005` 無站外公開全文，維持「未讀」）。
- 查詢字串 `"Artemis I" "first bending mode" OR "1st bending mode" "Hz" OR "damping"`：回傳 `6` 筆結果；均為商軟 Artemis Modal 討論串與無關論文。
- 查詢字串 `"SLS" "Artemis I" "post-flight" "bending" OR "flex" "mode"`：回傳 `20` 筆結果；均為新聞簡報、Reference Guide 或他國火箭論文。
- 查詢字串 `"Integrated Modal Test" "SLS" "damping" OR "1.38" OR "1.22"`：回傳 `19` 筆結果；無其他公開論文引述 `1.38 Hz` 或 `1.22 Hz` 之實測更新值。

#### C. 綜合研判（為何實測絕對頻率與實測阻尼比屬【找不到】）
由跨檔案全文比對可證實：NASA 對 SLS 飛行器之結構動態實測頻率與軸向座標實施嚴格出口管制（如 `20140011904` p. 2 明載因 ITAR 移除圖表座標軸標籤；`20210016255` 2021-09 初稿仍印出升空名義 FEM 第一俯仰彎曲頻率 `1.38 Hz` 與 IMT 地面候選模態 `1.22 Hz`，但同作者群於 2021-12 定稿 `20210024640` 已將兩者移除並改為正規化比率圖；2023–2024 年之 IMT 簡報 `20230008833` 與動態移運／WDR OMA 論文 `20230018572` 亦全面僅公布百分比誤差或對 Mode 1 之正規化頻率）。因此，目前公開文獻可取得 **SLS Block 1 名義 FEM 頻率（`1.38 Hz`／`1.22 Hz`）、試驗至飛行不確定度邊界（`9%`）與設計／建模阻尼假設（`≤ 0.5%`、`1%`）**，但 **IMT 實測與 Artemis I 飛行實測之絕對頻率（含 Max-Q／MECO、偏航平面）與實測結構阻尼比** 均無公開一手數值，故 #6、#7 誠實標註為【找不到】。

## 推導與類比說明

本交付檔之 7 筆紀錄均直接針對派工 G-37 所指定之 SLS Block 1（Artemis I）本身，故表內無【推導】與【類比】項目（各 0 筆）。若製作端後續將 #1–#5 寫入 `data/reference/c106/sources.yaml` 作為 Starship V3（C106）之外部參考系統，該檔既有慣例係將 SLS 紀錄標記為 `source_kind: primary` 且 `analog: true`（相似性與差異理由可沿用同檔 `sls_artemis_integrated_modal_test` 之既有說明：SLS Block 1 同為超重型低溫液體核心級運載火箭，但具有兩具固態助推器且直徑、質量比與構型均異於 Starship V3，數值不可直接作為 Starship 參數）。

## 給製作端的建議

1. **可更新 `data/reference/c106/sources.yaml` 中 `sls_first_bending_absolute` 之狀態說明，並嚴格區分「模型名義值／設計假設」與「實測值」**：
   - 既有紀錄 `sls_first_bending_absolute` 目前註記找不到任何 SLS 第一彎曲模態絕對頻率或阻尼。本次於 NASA NTRS 查得 3 份先前未檢視之一手 PDF（`20210016255`、`20140008731`、`20210021973`），可補充以下經全文驗證之一手數值（納入 `c106` 時須維持 `analog: true`）：
     - 升空飛行組態名義 FEM 第一俯仰彎曲模態（Mode 91）：`1.38 Hz`（`20210016255` p. 4）；IMT 地面組態最佳對應候選模態（Mode 12）：`1.22 Hz`（`20210016255` p. 4）；Block 1 第一俯仰／偏航彎曲模態對試驗至飛行頻率不確定度邊界：`9%`（`20210016255` p. 5、`20210024640` p. 5）。
     - 飛行控制彎曲濾波器保守設計假設黏性阻尼比：`≤ 0.5%`（`20140008731` p. 8；另見 `20230000427` p. 10 之 `ζ_i = 0.005`）；升空前 CLA 自由—自由模型設定之模態阻尼比：`1%`（`20210021973` PDF p. 6）。
   - 同時建議保留「IMT 實測與 Artemis I 飛行實測之絕對頻率（含 Max-Q／MECO、偏航平面）及實測結構阻尼比」為 `unverified`（【找不到】），並附註 `20140011904` p. 2 之 ITAR 遮蔽說明與 `20210024640` 定稿改為正規化圖表之事實，避免未來誤把模型名義值（`1.38 Hz`）或設計假設阻尼（`0.5%`／`1%`）當成飛行實測值。
2. **與既有 `saturn_v_as503_modes.yaml` 之交叉對照**：
   - `data/reference/c106/sources.yaml` 既有 Saturn V AS-503 飛行實測第一橫向彎曲模態（升空約 `1.076 Hz`，燃燒中段 `0.891–1.309 Hz`）與 SP-8055 設計準則（結構阻尼假設上限 `1%`、太空梭最嚴苛假設 `0.5%`），本次查得之 SLS Block 1 名義升空第一俯仰彎曲頻率 `1.38 Hz` 與飛控／CLA 阻尼假設 `0.5%`／`1%` 在量級與設計準則上均與既有類比完全一致。

## 審查回覆

（初次提交，無審查意見待回覆。）
