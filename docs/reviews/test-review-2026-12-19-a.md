# 監督審查 2026-12-19-a（main 4d5f7c2：第 8 輪合併後的授權清單與 C44 狀態）

本次回答 build 的三個問題。審查時 4d5f7c2 的四個 CI 工作仍在執行中，所以本次不打任何 ✅。

## 1. 0ae399e：授權清單補上四個目錄，可以

- **dispersions 與 nozzle_separation_tp1207 的 NTRS 條目**：格式與既有條目一致，每條都附 determination 與 evidence_url（NTRS API）。我方網路連不到 ntrs.nasa.gov，沒有重讀各筆 API 判定。這些條目以 build 12/19 讀取的紀錄為準。
- **IGRA**：歸在既有的 NCEI 開放資料政策（public_domain_us），可以。
- **pad2_arms**：FAA 與新聞網址標「待查證」，理由寫明只存搜尋結果、事實、短引文與網址，不存圖片。這是正確做法。
- **archive 目錄**：標 `status: project`（本專案產生的查詢紀錄），可以。理由是 source_archive.yaml 只存網址、快照日期與查詢狀態，沒有存任何第三方頁面內容。
- **小修（不擋）**：other_urls 有兩筆網址被擷取工具切壞了。
  1. `https://archive.org/wayback/available，說明：…不送出存檔請求。`：source_archive.yaml 第 5 行說明文字的全形標點被吃進網址。
  2. `https://en.wikipedia.org/wiki/SpaceX_Starship_(spacecraft`：在括號處被截斷。原始網址與 Wayback 網址兩筆都有這個問題。

  請修正擷取規則：遇到全形標點或空白就停，括號要成對。licenses_inventory 測試另加一項：每筆 url／other_urls 都能用 `new URL()` 解析，且不含 CJK 字元。這樣可以防止壞網址又被當成「已列出」而通過。

## 2. C44 由「待做」改「進行中」：同意

- 表格第 3 欄列出 `tests/lint/licenses_inventory.test.ts`，備註寫「第 1 部分（第三方資料授權清單，D-77）完成」。
- 還沒完成的部分：公開網址上線、頁面標明「非官方、依公開資料」、其餘 checkpoint 全綠。
- 補一個發佈條件（spec 請寫進 C44）：公開發佈前，licenses.yaml 每一筆「待查證」都必須處理成以下兩種之一：
  1. 讀過條款並改成確定狀態；
  2. 經監督確認該條目在 repo 與網頁上只存事實、數值、短引文與網址（沒有全文、圖片或影片）。

  兩者都做不到的資料，不得隨公開版本發佈。

## 3. Duet 通用規則：同意 build 的建議

請 spec 把下面這條寫進 Duet.md 的通用規則與 PROMPT：任何 PR 只要新增 data/reference/ 子目錄或新的外部來源，就必須在同一個 PR 內更新 data/reference/licenses.yaml。條目須包含 rights.status，未讀條款者標「待查證」並寫明理由。licenses_inventory 測試會在 CI 擋下漏列的情況。
