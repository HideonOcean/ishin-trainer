# 《人中之龍 維新！極》物品修改器（Steam / Xbox）

[简体中文](README.md) | **繁體中文** | [English](README.en.md) | [日本語](README.ja.md)

[下載最新版本](https://github.com/HideonOcean/ishin-trainer/releases/latest) · [原始碼](https://github.com/HideonOcean/ishin-trainer)

面向《人中之龍 維新！極》的單機離線記憶體修改器，定位為**物品 / 數值編輯器**。同一個 exe 同時支援 Steam 與 Xbox / WinGDK，附加時自動辨識行程並載入對應偏移；內嵌中文字型，無需 .NET / VC++ Runtime。

> 僅限單機離線使用。修改前請備份存檔。

---

## 功能與操作

### 快速開始

1. 啟動遊戲並載入存檔，進入遊戲世界。
2. 以管理員身分執行 `IshinTrainer.exe`。
3. 若未自動附加，點擊頂部「附加遊戲」。
4. 點擊表格列修改；「修改即生效」開啟時按「確定」立即寫入，關閉時按頁籤上的「保存修改 (N)」。
5. 修改後在遊戲內觸發一次存檔。

頂部可切換語言（简体 / 繁體 / English / 日本語），介面、物品、人物、技能名稱會一起切換。無邊框視窗固定 1560×878（實體像素），拖曳左上角標題文字即可移動；編輯視窗固定 1080×675，內容超出時捲動。

### 頁面

| 頁面 | 內容 |
|---|---|
| 基礎數值 | 金錢、德、木牌、將棋點數、鬥玉、抽獎券、熱血值 / MAX、體力 / MAX |
| 修行 | 四個流派的等級與魂珠 |
| 物品欄 | 持有物品、倉庫、農作物、魚類、裝備材料 |
| 隊士 | 400 名隊士的等級、經驗、轉生、技能等級等；技能槽一鍵填充 |
| 裝備 | 刀、特殊武器、槍、特殊彈、護額、護胸、護手 |

### 鎖定

- 列首勾選鎖定整列，欄頭勾選鎖定目前頁面所有有資料的列；再次點擊解除。
- 右鍵單一數值可只鎖定該欄位。
- 鎖定不持續強制寫入：每約 1000ms 檢查一次，遊戲改寫鎖定欄位時才寫回。
- 頂部「解除鎖定」在有鎖定時閃爍紅色，點擊一次清除全部鎖定。

### 物品與裝備

- 物品欄各子項、隊士、裝備各分類都帶搜尋框：輸入即查，符合的列置頂，其餘列保持原順序。
- 倉庫支援輸入即查的模糊搜尋，符合的列置頂。
- 物品清單依 `CARRY_ITEM_COLLECTIBLE_NUM` 過濾店內/展示變體，避免「雞肉鍋飯」這類同名重複。
- 農作物 / 魚類 / 裝備材料名稱後標註「(已發現) / (未發現)」：未發現物品的 ID 只有低 16 位（如 `0x005A`），修改數量會補上 `0x10000` 高位（`0x1005A`），遊戲圖鑑隨之為已知。
- 倉庫與特殊彈同一物品 ID 不能佔兩個槽位；已存在的 ID 在清單中變灰並標「（已存在）」。
- 特殊彈只顯示數量，等級寫入時固定為粗鈍，數量為 0 時保留 ID。
- 印槽位依 `item_weapon_parameter.bin` 的 `slot_num` 偵測（0–4），並與記錄中已使用的槽位取較大值；吉行 / 旋風等靜態表標 0 的特殊武器也能顯示實際槽位。
- 印等級為 0 視為空槽，不顯示殘留技能名；裝備表列高依文字換行數量自適應。
- 刀 / 特殊武器 / 槍 / 特殊彈 / 護額 / 護胸 / 護手依 `item.bin` 的 `KIND` 分類，分類不符的項目會提示。

---

## 下載與執行

從 [Releases](https://github.com/HideonOcean/ishin-trainer/releases/latest) 下載 `IshinTrainer-v1.0.0-win64.zip`，解壓後保持以下結構，直接執行 `IshinTrainer.exe`：

```text
IshinTrainer.exe
Language/
  UI.db
  zh-Hans.db
  zh-Hant.db
  en.db
  ja.db
```

---

## 其他

### 儲存庫結構

| 路徑 | 說明 |
|---|---|
| `dist_rust/IshinTrainer.exe` | 修改器成品 |
| `dist_rust/Language/*.db` | 四語語言包與 `UI.db` |
| `rust/` | Rust 原始碼與建置腳本 |
| `docs/` | 功能文件、資料庫設計、效能評估、官方文字 |
| `tools/` | 資料產生腳本 |
| `research/` | 偏移、物品分類、武器槽位等研究資料 |

### 語言庫

- `Language/` 下每個 `*.db` 是一個語言槽（`UI.db` 除外），執行時掃描 `meta` 自動發現，按 `meta.order` 排序。
- 語言庫包含 `ui_text`（介面文案）和按分類拆分的 `item_<category>` 表；`UI.db` 保存文案 ID 註冊表與物品分類。
- 原始碼只引用 `ui.<group>.<name>`，不保存介面文案。沒有任何語言庫時，介面顯示 UI ID，物品名顯示原始十六進位值。
- 新增語言只需放入一個帶 `meta.code/name/order` 的庫；`tools/gen_ui_strings.py` 可重建分類表與 `item_all` 檢視。

### 已知限制

- 物品 24-byte 格距、u24 數量與各分類格數仍需在實際存檔中驗證。
- 農作物 / 魚類 / 裝備材料的「已發現」依物品 ID 是否帶 `0x10000` 高位判斷；已發現但數量為 0 的物品仍顯示「已發現」。
- 簡中缺失的項目回退到日文；日文也沒有的少量項目顯示內部名。
- 約 40 個 DLC / 內部物品在所有語言裡都沒有官方名稱。
- 隊士 / 技能簡體名由 OpenCC 轉換，可能與官方略有差異。
- 遊戲更新可能導致偏移失效。

---

## 依賴與建置

- Windows 10/11 x64、OpenGL 3.2、管理員權限。
- Rust MSVC toolchain、Visual Studio C++ Build Tools、Windows SDK。
- SQLite 由 `rusqlite`（`bundled`）靜態編譯進 exe，無需額外安裝。

```powershell
cd D:\Codes\ishin_trainer\rust
powershell -ExecutionPolicy Bypass -File build_rust.ps1
```

輸出到 `dist_rust\`。`cargow.bat` 內的 `vcvars64.bat` 路徑可依機器修改。

---

## 說明

- 僅供學習與單機離線使用，請勿用於連線或商業用途。
- 修改記憶體存在風險，請自行備份存檔。
- 本專案與 SEGA / RGG Studio 無關。
