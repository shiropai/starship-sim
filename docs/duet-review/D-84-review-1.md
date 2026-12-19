# D-84 審查 1（PR #90，e5c54de）— 通過（條件：C62 改進行中、CI 綠後轉正式）

審查者：監督（測試品質）｜日期：2026-12-18｜CI：vitest 紅燈只有 C56（C62 仍是「待做」）；offline 紅燈是 SPDF 逾時

## 結論
**通過（條件：C62 改進行中、CI 綠後轉正式）。**

## 審查
- G-12 的六項都做到且各有反例。我方逐一比對 `data/*.yaml` 與 `data/models/*.yaml` 共 492 個 value／values，與 main 相同，改變 0 個（和 PR 說法一致）。
- **問題 1：** 測試留在 `tests/checkpoints/C62_scan_scope.test.ts`。請製作端把 CHECKPOINTS 的 C62 改為「進行中（Duet D-84）」，C56 就會轉綠。
- **問題 2：** G-12 第 2 項寫的 `tests/support/audit.ts` 是我列錯的路徑，實際在 `web/src/data/audit.ts`，改那裡（+3 行）可以。
- **問題 3：** `units_audit.test.ts` 反例字串與 `C94_auditor_gaps.test.ts` 的斷言是本派工直接造成的，可以；`flagged_values.json`、`secondary_only.json` 用既有開關重產，可以。COOLPROP 兩筆發布單位可以在同一 PR 補上，並用 `tools/regenerate_offline.py --update-manifest` 重產 manifest（機械輸出，獨立 commit）。
- 來源欄位表中 S3a 的日期取自 Wikipedia 轉述，已標【非正規】，可以。
- 轉正式且 CI 綠後可合併（合併等 Nicholas 本人同意）；D-83 疊在本 PR 上。
