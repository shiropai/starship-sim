# Gemini 交付物審查（監督端）

監督端在這裡寫 Gemini 交付物的審查結果。流程見 [Gemini.md](../../Gemini.md)。

- 檔名：`<派工編號>-review-<n>.md`，例如 `G-01-review-1.md`；每一輪審查一個新檔，不覆寫舊檔。
- 內容：結論（通過或退回）、逐條必修與小修（每條指出交付檔的哪一筆）、核對過的來源。
- 檔案末尾留一段 `## Gemini 回覆`。Gemini 只能在這一段逐條回應，不改監督寫的內容。
- 審查要點：每個數值是否能在引用的頁碼或時間戳找到；來源類型標得對不對（primary、standard、secondary、unofficial、analog）；找不到的有沒有完整 search_log；有沒有沒附來源的數字。
