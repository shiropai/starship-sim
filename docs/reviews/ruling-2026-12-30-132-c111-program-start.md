# 監督裁定 132：C111 選增益的程式，能不能正式起跑

2026-12-30。對象：`c111-wip` 的 `781181e8be950e38d172941cd5d2481500e05a36`（和 `a38b9a4d` 的差異）。
沒有算、沒有看任何 Starship 餘裕。這份不是合併到 main 的放行。C111 不打勾。

## 1. 結論

**判法、選法、要算的點都通過。`781181e8` 先不要起跑：合併那一步可能要算 3 小時以上，時限是 2 小時。**
修法附在第 6 節，我寫好也試過了。照貼、四項 CI 全綠，就可以直接起跑，**不必再送審**（條件在第 5 節）。

## 2. 核對

| 項目 | 怎麼查 | 結果 |
|---|---|---|
| 判法（裁定 128、130、131） | 用我自己的程式（直接解運動方程式的頻率響應、自己數圈數、自己找交越）和 `try_look` 逐筆比，6,000 支隨機箭身，兩種要求各半 | 沒有一支不同，分數最多差 8×10⁻⁶。其中 M_α < 0 有 1,515 支。3 萬支沒有一支報錯 |
| 裁定 128 第 4 節 (a) | 新測試掃 108 個有複數根的系統，和手算 L(0) 比 | 修好了 |
| 裁定 128 第 4 節 (b) | 真的係數表、5° 與 10° 兩側、兩個平面、偏移正負 | 在 1e-3 + α²/3 以內，修好了 |
| 選增益 | 分份、分執行緒、經過檔案，和一個迴圈全部算完比 | 同一格、同分數、同一點 |
| 要算的點 | 49,152 個組合、4 條標稱軌跡；馬赫節點、換表、節流、最大動壓、關引擎前後都有 | 和裁定 128 第 3 節一樣 |
| 50 Hz 取樣 | 3 萬支裡餘裕過、取樣不過的有 73 支，抽看的 14 支都是增益加大後約 50 rad/s 的振盪 | 是已知的取樣影響，以取樣為準 |
| 時域多列的三項 | 讀程式，跑 `C111_outcome`、`C111_run` | 通過，只報告 |
| 方法第 3、5.0 節 | 和三份裁定對 | 一致 |

這個提交的五組 C111 餘裕測試我重跑過，47 項全過。

## 3. 流程與時間

**跑到一半不會被當成完整結果**：每一份算完才寫檔；沒寫出檔就不上傳；合併要 20 份全部成功才開始，而且會核對提交、份數、格子。逾時或中斷時後面全部不跑，也就沒有最後的結果檔。
只有名叫 `c111-gains-not-reviewed-not-validated` 的那一份算結果。`c111-gains-state` 是中途的狀態，**不可以引用**。

| 步驟 | 估計（我這台 4 核心量的） | 時限 |
|---|---|---|
| 一輪，每份 | 約 2.1 小時（每個餘裕 0.63 毫秒，3 格、7,900 萬點、20 份） | 5.9 小時，GitHub 慢一倍也夠 |
| 驗算選定的一格，每份 | 約 1.3 小時 | 5.9 小時，夠 |
| **合併** | **最多 208 處 × 208 格，每次都重新打開那一處，每次 0.25 秒，共約 3 小時** | **2 小時，不夠** |

製作端沒有量到合併，是因為假箭身打開不用時間。每一處只打開一次，就降到幾分鐘，結果逐位相同。

## 4. 四個讀法

| 讀法 | 裁定 |
|---|---|
| T_k 取標稱程式清塔那一步，7.6 秒 | **同意。** `LowSpeed::Linear` 就是從清塔開始俯仰。偏角我重算是 1.0°、1.3°、1.7°、2.5°。先前誤讀要留在方法文件裡 |
| 固定路徑沒有增益交越：0 分、不通過、另外計數、不停 | **同意。** 裁定 131 的意思是不可以默默算過，0 分加計數做到了 |
| 低頻另列的交越只寫總計與最差值 | **同意。** 最差的那一點有編號，可以重算 |
| 最多 4 輪，分不出來寫「還沒定案」 | **同意。** 「還沒定案」不等於「不能確定」。之後可以加輪數接著算，規則不變 |

## 5. 起跑的條件，與起跑後不得改的

**可以起跑的提交**：`781181e8` 之上，只改下面兩個檔案的那一個提交，四項 CI 全綠：
- `tests/checkpoints/C111_gains_run.rs`，內容要和第 6 節一樣。檢查：`git hash-object` 等於 `b2972be0aa294819db241c4be01fef843fa37023`。
- `docs/findings/C111_ascent_control_method.md`（可以不改），只寫入這一份裁定。

`git diff --name-only 781181e8 <新提交>` 多出別的檔案，或雜湊不同，就要送審。起跑前不要再併入 main。

**起跑後不得改**：
1. 餘裕要求 3 dB／20°、6 dB／30°，漂移根上限 0.0126 1/s，低頻界線 0.0182 rad/s，M_α < 0 的整套判法。
2. 208 格的範圍與間距、分數的算法、同分取低頻的規則、種子。
3. 組合、時間點、攻角、氣動表、質量、致動器、T_k 與偏角。
4. 取樣驗算的倍數與上限。

**看到結果後怎麼走，現在寫定**：

| 結果 | 下一步 |
|---|---|
| `passed` | 送審，審過才跑時域（第 3、4 條） |
| `nothing chosen`，而且所有上界都小於 1 | 「不能確定」，停下送審。不放寬、不加格子 |
| 還沒定案 | 加輪數，從頭重跑或接著算都可以 |
| `failed`，原因是 1 秒的點分數小於 1；或要求全部改 1 秒 | `C111_EVERY` 改成 1，全部重跑 |
| `failed`，只因為取樣沒過 | 送審。規則先定好：照分數順序取下一格，做同樣的驗算，第一個全過的就是選定的。不得用別的理由挑 |
| 程式報錯 | 停下，送那一點的編號 |

已經用 1 秒跑的那一次，程式仍可能印出「everything again with moments 1 s apart」。那時沒有更密的要跑，只要 `failed` 與 `sampled_not_held` 都是 0，就當成跑完，照列差多少，送審。

**可以改而不必送審**（各自要新提交與綠的 CI）：份數與 matrix、輪數、`C111_EVERY` 改成 1、時域超過 10° 時的 `C111_MORE_ANGLES`。份數不影響結果，測試驗過。

這一步通過只是**設計條件**，不是 C111 通過。

## 6. 要貼的修改

```diff
diff --git a/tests/checkpoints/C111_gains_run.rs b/tests/checkpoints/C111_gains_run.rs
index 77a7dfb..b2972be 100644
--- a/tests/checkpoints/C111_gains_run.rs
+++ b/tests/checkpoints/C111_gains_run.rs
@@ -261,6 +261,54 @@ fn everything_of_starship_is_listed() {
     assert_eq!(corners.len(), 8);
 }
 
+/// `try_harden` with every place opened once: to open one of Starship takes a quarter
+/// of a second, and there may be 208 places for 208 cells (ruling 132).
+fn harden_once(source: &dyn Source, bounds: &[Bound]) -> Vec<Bound> {
+    let opened = std::cell::RefCell::new(std::collections::BTreeMap::<usize, Look>::new());
+    let look = |n: usize| -> Result<Look, InputError> {
+        if let Some(l) = opened.borrow().get(&n) {
+            return Ok(*l);
+        }
+        let l = try_look_at(source, n)?;
+        opened.borrow_mut().insert(n, l);
+        Ok(l)
+    };
+    try_harden(bounds, |n, c| Ok(look(n)?.try_judge(c)?.score)).unwrap()
+}
+
+/// Counts how often a member is opened.
+struct Counted(MadeUp, std::sync::atomic::AtomicUsize);
+
+impl Source for Counted {
+    fn total(&self) -> usize {
+        self.0.total()
+    }
+    fn is_nominal(&self, member: usize) -> bool {
+        self.0.is_nominal(member)
+    }
+    fn times(&self, member: usize) -> Vec<(f64, bool)> {
+        self.0.times(member)
+    }
+    fn angles(&self, member: usize) -> usize {
+        self.0.angles(member)
+    }
+    fn try_open(&self, member: usize) -> Result<Open<'_>, InputError> {
+        self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
+        self.0.try_open(member)
+    }
+}
+
+#[test]
+fn a_join_opens_every_place_once() {
+    let (plain, cells) = (MadeUp { worst: 1.2 }, some_cells());
+    let few = try_few(&plain, &cells, &share_of(41, 0, 1), SEED, 3).unwrap();
+    let hard: std::collections::BTreeSet<usize> = few.iter().map(|b| b.look).collect();
+    let counted = Counted(MadeUp { worst: 1.2 }, Default::default());
+    let once = harden_once(&counted, &few);
+    assert_eq!(once, try_harden(&few, |n, c| Ok(try_look_at(&plain, n)?.try_judge(c)?.score)).unwrap());
+    assert!(hard.len() > 1 && counted.1.into_inner() == hard.len());
+}
+
 /// What one step of the run is told; see `a_step_of_the_search`.
 struct Order<'a> {
     step: &'a str,
@@ -310,8 +358,7 @@ impl Order<'_> {
                 let after = if next_cells(&before).is_empty() {
                     before
                 } else {
-                    let all = load(self.every);
-                    try_harden(&before, |n, c| Ok(try_look_at(all.as_ref(), n)?.try_judge(c)?.score)).unwrap()
+                    harden_once(load(self.every).as_ref(), &before)
                 };
                 text(&self.head("state", 0), &after)
             }
```
