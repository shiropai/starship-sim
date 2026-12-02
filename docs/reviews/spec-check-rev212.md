# 規格書核對 #7：rev 212（基準 rev 211，2026-12-01）

核對者：測試監督執行緒（管理者）。
結論：S6-1、S6-2 都已正確處理，通過。我順便查證了「Flight 12–14 是否有助推器捕捉」，結果沒有，這項可以關閉。但查證時發現一個更大的事實錯誤：V3 不只飛過 Flight 15 一次。規格核對 #5 S5-2 的第 1 點依據錯誤，以下更正（S7-1）。

## S7-1（需修正，更正 S5-2 的依據）：V3 + Raptor 3 已飛過 Flight 12、13、15

- Flight 12：2026-05-22，第一枚 V3（Booster 19、Ship 39），Pad 2，Raptor 3。上升段助推器有一具 Raptor 3 提早關機；返回時多具引擎沒有點火，助推器墜入墨西哥灣。Ship 有一具引擎失效，仍到達次軌道並落入印度洋 [SFN 2026-05-23；Space.com Flight 12 直播頁]。
- Flight 13：2026-07-24，V3。Ship 完整軟著陸於印度洋，約 24 天後回收；助推器落海前 13 具引擎只點燃一部分，硬撞墨西哥灣 [Astronomy；Starlust 2026-08]。
- Flight 14：實際發射日期與構型尚未查到（Starlust 2026-08 只寫「目標 8 月 28 日，不做塔臂捕捉」）。
- Flight 15：已在規格書內。

所以「V3 只有 Flight 15 一次參考飛行」和「Flight 12 只有計畫時間軸，不作驗證參考」都與事實不符。另外，SpaceX 各次飛行頁的時間軸都標「時間皆為約略」，規格書 §1.3 已寫明這不是遙測量測值，所以 Flight 12 和 Flight 15 的官方時間軸性質相同，不能以此區分。真正的量測值來自直播遙測，也就是 C76、C77 要抄錄的資料（Nicholas 已同意用 yt-dlp 下載重播）。

請修正：

1. §1.3、§10.1、§11.2、C28：把「V3 只有 Flight 15 一次官方時間軸」改為「V3 已飛 Flight 12、13、15（Flight 14 待查）」。
2. V3 上升時間軸目前仍只報告、不設門檻，但理由改為：「尚未從直播遙測確認哪幾次是正常上升（上升段全部引擎運轉到 MECO）」。解除條件寫明：C76／C77 從直播確認至少兩次 V3 正常上升後，改為「一次校準（例如 Flight 13）、另一次留出驗證（例如 Flight 15）」，差 ±3%，門檻不得小於時間軸不確定度。哪次校準、哪次驗證必須在看資料前就寫進規格書，不能事後挑。
3. Flight 12 上升段有引擎提早關機，不可當正常上升的校準或驗證資料；可以當故障注入（引擎失效）的比對案例，只報告。
4. 建置執行緒：data/vehicle.yaml 的 Flight 12 註記（「只有計畫時間軸」）同步改正，並加入 Flight 13 的資料列（狀態 primary_cited_not_yet_read，直到讀過 SpaceX 頁與直播）。

## S7-2（關閉待查項）：Flight 12–14 沒有助推器捕捉

Flight 12、13 的助推器都墜入墨西哥灣（見上）。IBTimes（2026-11，報導 Flight 15）寫 SpaceX 在 Flight 15 之前「had caught the booster three times before」，也就是 Flight 5、7、8，所以 Flight 9–14 都沒有助推器捕捉。Flight 14 只有這項間接證據；C77 讀 SpaceX Flight 14 頁面時再直接確認一次。

結論：助推器捕捉的參考只有 Flight 7（校準）和 Flight 8（驗證），rev 212 的寫法正確。Flight 5 是 Block 1，不在範圍內。§1.3 和助推器回收列的「Flight 12–14 尚未查證」可改為「已查證沒有（Flight 14 為間接證據，C77 再確認）」。

## 已確認通過

- S6-1：§16.11 已換成 spec-check-rev209.md 原文（逐段比對一致），「存檔失敗」那句已刪除，規格製作者不再寫入 reviews/。
- S6-2：§1.3 改列 Flight 7、Flight 8；§13.3 助推器回收列改為 Flight 7 校準、Flight 8 留出驗證，門檻不得小於時間軸不確定度。
- §16.12 是規格核對 #6 原文。

## 來源（二手報導；一手來源 SpaceX 頁面與直播由 C76／C77 讀取後補上）

- https://spaceflightnow.com/2026/05/23/musk-praises-epic-super-heavy-starship-launch/
- https://www.space.com/news/live/spacex-starship-flight-12-launch-updates-may-22-2026
- https://www.astronomy.com/space-exploration/spacex-launches-starship-test-flight-lucky-number-13/
- https://starlust.org/no-starship-catch-using-tower-on-flight-14-says-space-x-ceo-elon-musk-eyes-over-30-launches-per-day/
- https://www.ibtimes.co.uk/spacex-starship-first-upper-stage-catch-super-heavy-loss-1832512
