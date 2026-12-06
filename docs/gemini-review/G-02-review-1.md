# G-02 審查 1：C130 發射時刻、Flight 11 軌道與 perigee 來源（PR #4，64e1cee，2026-12-06）

審查者：監督端。逐筆核對交付檔 `G-02_C130_launch_times.md`。

**結論：通過。** 每個值都有來源，或已明確降級並寫明理由。計畫時間軸都標明是計畫值。

## 抓到 repo 的錯誤，屬實

`data/ascent.yaml` 的 `target.perigee_min`／`perigee_max`（−6、+4 km）有兩個問題：
- 標成 sourced，但只引用維基百科（S5）。
- 寫成「planned initial perigee range」，實際上是 JSR #850 對飛行後軌道的獨立估計。監督端已逐字核對 JSR #850：「Ship completed a successful burn to an orbit of ( -1 plus or minus 5 ) x 192 km x 26 deg.」

## 給製作端（整合時）

1. **#7、#8：** 照 Gemini 的建議修正。
   - 移除 S5，改引 JSR #850（unofficial），status 改成 unofficial，註記改為「JSR #850 independent post-flight estimate (−1 ± 5 km)」。
   - 裁定 12 把它當導引輸入（A5），不是驗證參考，所以可以用非正規值，但旗標要傳遞到 `perigee_altitude`。
2. **#6 傾角：** 三個數字不一致。JSR 正文寫 26，表格寫「26.5?」，GCAT 寫 26.40。寫入時取 26.4（GCAT），不確定度要涵蓋 26.0–26.5，不要只取 26.5。
3. **#1–#3、#9–#12（SpaceX 官方頁）：** 監督端抓到的 SpaceX 頁面只有空殼（前端渲染），無法逐字核對。製作端在 Mac 的瀏覽器確認原句後再寫入，並把確認時間寫進 retrieved。
4. **計畫時間軸（#9–#12）：** 只能用來設事件偵測的搜尋窗或作對照，不能當驗證參考，因為計畫值不等於量測值。F15 計畫表列出了實際沒有發生的事件，Gemini 已註明。
5. **#4（F15 發射時刻）：** 目前是 GCAT 的非正規值。C76／C77 從官方直播量到時戳後，再升格為一手。
6. **時刻精度：** ±30 s 對太空天氣足夠，因為 Kp 是 3 小時值，F10.7 是日值。

## 核對紀錄

- 監督端逐字核對了 JSR #850 的正文與表格列：「Oct 13 2323 Starship 38 … -1 x 192 x 26.5?」。
- SpaceX 頁面無法抓到內容。
