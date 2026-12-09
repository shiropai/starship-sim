# 外部工具清單

以下工具只以外部命令呼叫，程式碼、範本與資產都不複製、不改寫、不 vendor 進本 repo（README「授權」、規格書 §16.8）。

| 名稱 | 網址 | 授權 | 釘住的版本 | 用途 |
|---|---|---|---|---|
| Blender | https://www.blender.org | GPL-2.0-or-later | 5.3.0，安裝檔 SHA-256 `dacb8264197a3f7fda6001285a5a506fc97ee943881261c2c3bd63c882f22e05` | 無頭匯出、渲染、後處理（C63，裁定 21） |
| Sculta（npm `sculta-3d`） | https://github.com/wrong-nebula/sculta | GPL-3.0-or-later | 0.4.6，commit `c2d1aa94b5be42c4445678d0114efd30eaaed51a`，npm tarball SHA-256 `b9b839d7802572881ad0e5f0371e60c4f2e6b358c25f07c55e58190100a53420` | 選用：旋轉體零件 LOD1／LOD2 依段數重建（監督裁定 24）；CI 預設走 Blender 路線 |

## Sculta 輸出檢查（裁定 24 第 2 點）

2026-12-09 以 0.4.6 產生的 RVac 3 試用 GLB 檢查：glTF JSON 只有 `accessors`、`asset`、`bufferViews`、`buffers`、`meshes`、`nodes`、`scene`、`scenes`，沒有 `images`、`textures`、`materials`，網格只有腳本建的一個（`rvac`），asset 欄只有產生器名稱 `sculta-core 0.4`。沒有嵌入 Sculta 自己的網格或材質範本。同一腳本重跑兩次，GLB 的 SHA-256 相同（`b2b6dd8e…`）。

若 2027-01-09 前沒有零件實際用到 Sculta 的 LOD，移除這一列與相關路線。

## Claude 技能（`.claude/skills/`）

| 名稱 | 網址 | 授權 | 釘住的版本 | 用途 |
|---|---|---|---|---|
| Scientific Agent Skills（子集：paper-lookup、literature-review、citation-management、cantera、sympy、astropy） | https://github.com/k-dense-ai/scientific-agent-skills | MIT（`.claude/skills/LICENSE-scientific-agent-skills.txt`；sympy、astropy 技能自標其上游授權 BSD） | commit `06ce43d059369d7e1d7c3dad9f9df57c120f9368`（2026-12-09 取得） | 找文獻與 DOI、整理引用、Cantera 預燃室／燃燒室化學、符號推導、天文時間與座標換算 |

2026-12-09 Nicholas 指示安裝。全庫 177 個技能多為生醫與模型訓練用，只裝與本專案相關的 6 個，避免技能說明塞滿上下文。安裝前讀過每個 SKILL.md 與腳本：

- 刪除 `literature-review/scripts/generate_schematic.py` 與 `generate_schematic_ai.py`：它們把內容送到外部 AI 服務 OpenRouter 並需要 API 金鑰，不符合本專案不把資料送給外部服務的規則。
- 其餘腳本只連公開學術 API（OpenAlex、Crossref、arXiv、PubMed、DOI、DataCite 等），不需要金鑰；`search_google_scholar.py` 需另裝 `scholarly` 並爬 Google Scholar，預設不用。
- 技能內「引用 Scientific Agent Skills 論文」的段落不改變本專案的引用規則：數值一律引原始文件（第一準則），技能只是找資料的工具。
- 要更新版本時，換新 commit、重讀差異，並改這一列。
