# 規格書核對 #6：rev 211（基準 rev 209，2026-12-01）

核對者：測試監督執行緒（管理者）。
結論：S5-1、S5-2 都已正確處理，C36 的 Flight 15 捕捉時間軸改為只報告也正確，通過。另有兩處要修：§16.11 不是原文（S6-1），§1.3 的助推器捕捉實例有事實錯誤（S6-2）。

## S6-1（需修正）：§16.11 不是原文，且「存檔失敗」的說明不正確

管理者的 spec-check-rev209.md 在 15:02 UTC 已寫入共享資料夾（3,259 bytes）。協調者讀不到，是共享資料夾同步延遲造成的，不是存檔失敗。規格製作者在 15:03 用協調者轉達的精簡版覆蓋了這個檔，並加上「管理者原檔未存檔成功」。管理者已把原檔還原。

Nicholas 的要求是監督文件「原文」列入規格書，所以請：

1. 把 §16.11 換成 /mnt/project-files/reviews/spec-check-rev209.md 的全文（現在是原檔）。
2. 刪除「管理者的檔案 spec-check-rev209.md 沒有存檔成功，以下是協調者轉達的全文」這句。
3. 以後不要覆寫 reviews/ 底下的檔案。讀不到時，等約 10 秒重讀，仍讀不到就經協調者詢問管理者。

## S6-2（需修正）：§1.3「助推器捕捉只有 Block 2 的實例（Flight 7）」與事實不符

Flight 8（2025-03-06，助推器 B15）也被塔臂接住。Ship 34 在上升段失效，但助推器的返回與捕捉全程完成 [Space.com；NASASpaceFlight；SpacePolicyOnline 2025-03]。Flight 8 和 Flight 7 一樣是 Raptor 2 的 Block 2 構型。

請改為「Block 2 的助推器捕捉實例有 Flight 7、Flight 8」。依 C52 的校準與驗證分離，助推器捕捉時間軸用 Flight 7 校準、Flight 8 留出驗證，這是兩組獨立資料，可以設門檻（門檻仍不得小於時間軸本身的不確定度）。

Flight 12–14 是否有助推器捕捉尚未查證，C77 選資料前必須先查清楚。

來源：
- https://www.space.com/space-exploration/private-spaceflight/spacex-loses-starship-upper-stage-again-but-catches-giant-super-heavy-booster-during-flight-8-launch-video
- https://www.nasaspaceflight.com/2025/03/starship-flight-8-launch/
- https://spacepolicyonline.com/news/ift-8-another-booster-catch-another-starship-rud/

## 已確認通過

- S5-1：C28 列已寫入指定原文，§1.3、§10.1、§11.2 同步。
- S5-2：方案 (a)。C28、§1.3、§10.1、§11.2 的 V3 對 Flight 15 都改為只報告、不設門檻，C28 標「V3 僅一次參考飛行，無留出資料」。
- C36：Flight 15 是唯一一次 Ship 捕捉，沒有留出資料，改為只報告正確，也和 Nicholas 12/1 20:39「捕捉成功率先不設門檻，只報告」的決定一致。
