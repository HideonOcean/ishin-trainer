# 《如龙维新！极》官方文本导出的明文

来源：Xbox / WinGDK 游戏包
`LikeaDragonIshin/Content/Localization/Game/{zh-Hans,zh-Hant}/Game.locres`
与 `Content/Projects/Devil2/data/boot/item.bin`（NAME 列）。

| 文件 | 说明 |
|---|---|
| `zh-Hans_full.tsv` | 简体完整文本，共 20,550 条；列为 namespace/key/text，换行以 `
` 表示 |
| `zh-Hant_full.tsv` | 繁体完整文本，共 18,333 条 |
| `zh-Hans_items.txt` | 简体物品相关（`item_*` 命名空间） |
| `zh-Hant_items.txt` | 繁体物品相关 |
| `zh-Hans_equipment.txt` | 简体装备/武器/技能相关（按关键字过滤） |
| `zh-Hant_equipment.txt` | 繁体装备/武器/技能相关 |
| `items_bilingual.tsv` | 247 项物品的 ID / 内部名 / 官方简体 / 官方繁体对照 |
| `item_names_by_index.tsv` | 全部 872 个物品索引的内部名与官方简繁名称（材料等 ID 按低 16 位查此表） |
| `zh-Hans_namespaces.txt` / `zh-Hant_namespaces.txt` | 命名空间条目数统计 |

说明：
- 带 `<symbol=...>`、`<kf:...>` 等标签的是游戏内富文本标记。
- `item_name` 是物品名称；`item_explanation` 是物品说明。
- 极少数物品没有 `item_name` 条目，已用 `item_explanation` 引号内名称补全；仍缺失的 8 项保留原始名称。
