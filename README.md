# 《如龙 维新！极》物品修改器（Steam / Xbox）

**简体中文** | [繁體中文](README.zh-Hant.md) | [English](README.en.md) | [日本語](README.ja.md)

[下载最新版本](https://github.com/HideonOcean/ishin-trainer/releases/latest) · [源代码](https://github.com/HideonOcean/ishin-trainer)

面向《如龙 维新！极》的单机离线内存修改器，定位为**物品 / 数值编辑器**。同一个 exe 同时支持 Steam 与 Xbox / WinGDK，附加时自动识别进程并加载对应偏移；内嵌中文字体，无需 .NET / VC++ Runtime。

> 仅限单机离线使用。修改前请备份存档。

---

## 功能与操作

### 快速开始

1. 启动游戏并载入存档，进入游戏世界。
2. 以管理员身份运行 `IshinTrainer.exe`。
3. 若未自动附加，点击顶部「附加游戏」。
4. 点击表格行修改；「修改即生效」开启时按「确定」立即写入，关闭时按页签上的「保存修改 (N)」。
5. 修改后在游戏内触发一次存档。

顶部可切换语言（简体 / 繁體 / English / 日本語），界面、物品、人物、技能名称会一起切换。无边框窗口固定 1560×878（物理像素），拖动左上角标题文字即可移动；编辑窗口固定 1080×675，内容超出时滚动。

### 页面

| 页面 | 内容 |
|---|---|
| 基础数值 | 金钱、德、木牌、将棋点数、斗玉、抽奖券、热血值 / MAX、体力 / MAX |
| 修行 | 四个流派的等级与魂珠 |
| 物品栏 | 持有物品、仓库、农作物、鱼类、装备材料 |
| 队士 | 400 名队士的等级、经验、转生、技能等级等；技能槽一键填充 |
| 装备 | 刀、特殊武器、枪、特殊弹、护额、护胸、护手 |

### 锁定

- 行首勾选锁定整行，列头勾选锁定当前页所有有数据的行；再次点击解除。
- 右键单个数值可只锁定该字段。
- 锁定不持续强写：每约 1000ms 检查一次，游戏改写锁定字段时才写回。
- 顶部「解除锁定」在有锁定时闪烁红色，点击一次清除全部锁定。

### 物品与装备

- 物品栏各子项、队士、装备各分类都带搜索框：输入即查，匹配行置顶，其余行保持原顺序。
- 仓库支持输入即查的模糊搜索，匹配行置顶。
- 物品列表按 `CARRY_ITEM_COLLECTIBLE_NUM` 过滤堂食/展示变体，避免「鸡肉锅饭」这类同名重复。
- 农作物 / 鱼类 / 装备材料名称后标注「(已发现) / (未发现)」：未发现物品的 ID 只有低 16 位（如 `0x005A`），修改数量会补上 `0x10000` 高位（`0x1005A`），游戏图鉴随之为已知。
- 仓库与特殊弹同一物品 ID 不能占两个槽位；已存在的 ID 在列表中置灰并标「（已存在）」。
- 特殊弹只显示数量，等级写入时固定为粗钝，数量为 0 时保留 ID。
- 印槽位按 `item_weapon_parameter.bin` 的 `slot_num` 检测（0–4），并与记录中已使用的槽位取较大值；吉行 / 旋风等静态表标 0 的特殊武器也能显示实际槽位。
- 印等级为 0 视为空槽，不显示残留技能名；装备表行高按文本换行数量自适应。
- 刀 / 特殊武器 / 枪 / 特殊弹 / 护额 / 护胸 / 护手按 `item.bin` 的 `KIND` 分类，分类不符的条目会提示。

---

## 下载与运行

从 [Releases](https://github.com/HideonOcean/ishin-trainer/releases/latest) 下载 `IshinTrainer-v1.0.0-win64.zip`，解压后保持以下结构，直接运行 `IshinTrainer.exe`：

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

### 仓库结构

| 路径 | 说明 |
|---|---|
| `dist_rust/IshinTrainer.exe` | 修改器成品 |
| `dist_rust/Language/*.db` | 四语语言包与 `UI.db` |
| `rust/` | Rust 源码与构建脚本 |
| `docs/` | 功能文档、数据库设计、性能评估、官方文本 |
| `tools/` | 数据生成脚本 |
| `research/` | 偏移、物品分类、武器槽位等研究数据 |

### 语言库

- `Language/` 下每个 `*.db` 是一个语言槽（`UI.db` 除外），运行时扫描 `meta` 自动发现，按 `meta.order` 排序。
- 语言库包含 `ui_text`（界面文案）和按分类拆分的 `item_<category>` 表；`UI.db` 保存文案 ID 注册表与物品分类。
- 源码只引用 `ui.<group>.<name>`，不保存界面文案。没有任何语言库时，界面显示 UI ID，物品名显示原始十六进制值。
- 新增语言只需放入一个带 `meta.code/name/order` 的库；`tools/gen_ui_strings.py` 可重建分类表与 `item_all` 视图。

### 已知限制

- 物品 24-byte 格距、u24 数量与各分类格数仍需在实际存档中验证。
- 农作物 / 鱼类 / 装备材料的「已发现」按物品 ID 是否带 `0x10000` 高位判断；已发现但数量为 0 的物品仍显示「已发现」。
- 简中缺失的条目回退到日文；日文也没有的少量条目显示内部名。
- 约 40 个 DLC / 内部物品在所有语言里都没有官方名称。
- 队士 / 技能简体名由 OpenCC 转换，可能与官方略有差异。
- 游戏更新可能导致偏移失效。

---

## 依赖与构建

- Windows 10/11 x64、OpenGL 3.2、管理员权限。
- Rust MSVC toolchain、Visual Studio C++ Build Tools、Windows SDK。
- SQLite 由 `rusqlite`（`bundled`）静态编译进 exe，无需额外安装。

```powershell
cd D:\Codes\ishin_trainer\rust
powershell -ExecutionPolicy Bypass -File build_rust.ps1
```

输出到 `dist_rust\`。`cargow.bat` 内的 `vcvars64.bat` 路径可按机器修改。

---

## 说明

- 仅供学习与单机离线使用，请勿用于联机或商业用途。
- 修改内存存在风险，请自行备份存档。
- 本项目与 SEGA / RGG Studio 无关。
