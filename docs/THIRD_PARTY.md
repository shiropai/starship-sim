# 外部工具清單

以下工具只以外部命令呼叫，程式碼、範本與資產都不複製、不改寫、不 vendor 進本 repo（README「授權」、規格書 §16.8）。

| 名稱 | 網址 | 授權 | 釘住的版本 | 用途 |
|---|---|---|---|---|
| Blender | https://www.blender.org | GPL-2.0-or-later | 5.3.0，安裝檔 SHA-256 `dacb8264197a3f7fda6001285a5a506fc97ee943881261c2c3bd63c882f22e05` | 無頭匯出、渲染、後處理（C63，裁定 21） |
| Sculta（npm `sculta-3d`） | https://github.com/wrong-nebula/sculta | GPL-3.0-or-later | 0.4.6，commit `c2d1aa94b5be42c4445678d0114efd30eaaed51a`，npm tarball SHA-256 `b9b839d7802572881ad0e5f0371e60c4f2e6b358c25f07c55e58190100a53420` | 選用：旋轉體零件 LOD1／LOD2 依段數重建（監督裁定 24）；CI 預設走 Blender 路線 |

## Sculta 輸出檢查（裁定 24 第 2 點）

2026-12-09 以 0.4.6 產生的 RVac 3 試用 GLB 檢查：glTF JSON 只有 `accessors`、`asset`、`bufferViews`、`buffers`、`meshes`、`nodes`、`scene`、`scenes`，沒有 `images`、`textures`、`materials`，網格只有腳本建的一個（`rvac`），asset 欄只有產生器名稱 `sculta-core 0.4`。沒有嵌入 Sculta 自己的網格或材質範本。同一腳本重跑兩次，GLB 的 SHA-256 相同（`b2b6dd8e…`）。

若 2027-01-09 前沒有零件實際用到 Sculta 的 LOD，移除這一列與相關路線。
