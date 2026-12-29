# 0010 三個自動檢查：保護檔案、合併條件、正式計算

背景：2026-12-29 Nicholas 同意減少審查、合併不必再問他，但自動化不要太鬆。監督端每項只在完成時審一次，下面三個檢查補上中間的缺口。規則寫在 `tools/guard/`，測試在 `tests/lint/guard.test.ts` 與 `tests/lint/formal_runs.test.ts`。

## 1. 保護檔案（`.github/workflows/guard.yml`）

每個 PR 都跑。以下改動沒有審查就是紅燈：

- 測試少了行或改了行（含原始檔裡的 `#[cfg(test)]`）；加上 skip、ignore，或在既有測試檔加上提早 return
- `data/`（參數、門檻、報告都在裡面）、`tests/pictures/`、`.github/`、`determinism_hash`
- CI 會跑的檢查工具與測試設定、`Cargo.toml` 刪改的行
- `docs/CHECKPOINTS.md` 的 ✅ 有增減或改字

只新增測試會通過。PR 用的是 main 上的規則，所以改規則的 PR 不能替自己放行。第一個 PR（加入這個檢查的那一個）在 main 上還沒有規則，用的是它自己帶的，一樣會亮紅燈，要監督端放行。

**放行方法**：監督端在審查檔（`docs/reviews/`、`docs/duet-review/`、`docs/gemini-review/`）單獨寫一行

    放行提交：<40 碼 commit>

- 只提到 commit 不算放行，因為退回的審查也會提到。
- 放行的是那個 commit 的改動內容。之後併入 main 不必重審；改動內容再變，就要重審。
- 審查檔可以在這個 PR 裡，也可以在監督端推的分支（`supervisor-review-*` 或 `claude/*`；`duet/`、`gemini/` 不算）。在分支時只要重跑這一項，不必多一個 commit 重跑全部 CI；審查檔之後仍要併入 main。

限制：所有提交用同一個 GitHub 帳號，程式分不出放行那一行是誰寫的。只有監督端可以寫。

## 2. 合併條件（`node tools/guard/gate.mjs <PR> [--merge]`）

在最新的 main 上執行。以下每一條都要成立，否則拒絕並列出原因：

- 四項 CI 與保護檔案檢查都存在，而且在這個 head 上是 success；缺一項也算不過
- main 已包含在 head 裡，main 自己的四項 CI 也全綠
- cargo、vitest、playwright 各自實際跑的測試數不少於 main，略過數不多於 main（從 CI 紀錄讀）
- 用 main 的規則再查一次保護檔案

測試數確實該減少時，審查檔要寫 `測試數放行：<這個 head 的 40 碼 commit>`。加 `--merge` 才會合併，而且只合併檢查過的那個 head。

## 3. 正式計算（`.github/workflows/formal_run_gate.yml`）

- `ci.yml` 除了 main，也在 `*-wip`、`*-fly`、`run/**` 分支的 push 跑完整測試。
- 正式計算的 workflow，第一個 job 要用 `formal_run_gate.yml`，其他 job 都要等它。它確認四項 CI 已在**同一個 commit** 上通過（只算 push 觸發的，因為 PR 測的是與 main 合併後的內容），再留下 `formal_run.json`。
- 新的 `data/reports/*.json` 要有 `provenance`：`formal_run`（commit、run_id）、`local_run`（commit）或 `generated`（產生它的程式）。2026-12-29 以前的報告列在測試裡，不追溯。
