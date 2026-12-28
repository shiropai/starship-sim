# 監督確認（2026-12-27）：D-114 的三個來源只存事實

對象：`data/reference/c134/saturation/ancillary.yaml`（整合 PR #175，`3cb4481d`）。裁定的理由在 `docs/duet-review/D-114-review-1.md` 第 2 節，這裡放一份發布檢查認得的紀錄。

我確認儲存庫裡（也就是網頁能拿到的）關於下面三個來源的內容，只有係數、常數、公布的不確定度、兩個量測值、附頁碼的短引文和網址；沒有論文的檔案、圖、表格影像或內文段落。

| `licenses.yaml` 的條目 | 來源 |
|---|---|
| `c134_jpcrd_setzmann_wagner_1991` | Setzmann 與 Wagner，J. Phys. Chem. Ref. Data 20, 1061（1991） |
| `c134_jpcrd_stewart_jacobsen_wagner_1991` | Stewart、Jacobsen 與 Wagner，J. Phys. Chem. Ref. Data 20, 917（1991） |
| `c134_jres_armstrong_1955` | Armstrong、Brickwedde 與 Scott，J. Res. Natl. Bur. Stand. 55, 39（1955） |

- 三條的狀態維持「待查證」。
- 這三條的 `facts_only_confirmed` 請改指向本檔。發布檢查的規則不放寬，仍然只認 `docs/reviews/`。
- 檔案以後若加進表格、圖或更長的引文，本確認就失效，要重新送審。
