# UI 框架评估与组件化改造

> 目标：主窗口固定 1560×878，编辑窗口固定 1080×675；内容超出时滚动；
> 以「表格 / 列表 / 滚动 / 输入框」等功能组件为单位组织界面。

---

## 1. 改造前的问题

| 问题 | 表现 |
|---|---|
| `app.rs` 单体 | 约 4700 行，页面、状态、表格绘制、输入控件全部在一个文件 |
| 尺寸硬编码 | 主窗口 1440×810，编辑窗口 960×600，与新的布局目标不一致 |
| 编辑窗口无外层滚动 | 只有物品/武器候选列表有 `ScrollArea`；表单字段多时底部按钮被挤出窗口 |
| 表格行高固定 | 装备印文本较长时被裁切（上一版已改为内容自适应） |
| 组件不可复用 | `cell_ui`、`data_row`、`lock_header` 等只能通过 `app.rs` 内部函数使用 |

---

## 2. 改造后的结构

```text
rust/src/
  main.rs       窗口创建、字体、全局样式
  app.rs        页面状态、读写逻辑、各页面组合
  ui/
    mod.rs
    table.rs    单元格、表头、行、列宽、网格线、锁定勾选框
    list.rs     可滚动选择列表（ui::list::pick）
    scroll.rs   固定最大高度的垂直滚动容器（ui::scroll::vertical）
    input.rs    标题按钮、下划线数值框、搜索框、开关
```

### 2.1 表格组件 `ui::table`

从 `app.rs` 迁出：

- `body_font` / `row_height` / `tall_row_height` / `wrapped_row_height`
- `cell_ui` / `paint_cell` / `paint_cell_state`
- `lock_toggle` / `lock_toggle_cell`
- `RowHit` / `data_row` / `lock_header`
- `fill_widths_req` / `grid_row`
- `LOCK_BG` / `LOCK_FG`

`app.rs` 通过 `use crate::ui::table::*;` 使用，页面代码不再关心单元格绘制细节。

### 2.2 列表组件 `ui::list`

```rust
pub struct Entry {
    pub id: u32,
    pub text: String,
    pub enabled: bool,
    pub selected: bool,
}

pub fn pick(ui, id, width, max_height, entries) -> Option<u32>
```

物品选择窗口已改用它：空选项、可携带道具、已存在置灰、选中高亮、长文本换行都由组件处理。
武器候选列表仍保留原绘制（含「检测」「已存在」等标签），后续可同样迁移。

### 2.3 滚动组件 `ui::scroll`

```rust
pub fn vertical<R>(ui, id, max_height, add) -> R
```

编辑窗口的外层内容已使用它：

- 表单、搜索、武器/队士字段在 1080×675 内滚动。
- 底部「确定 / 取消 / 删除」按钮固定在滚动区之外，不随内容滚走。
- 物品/武器候选列表仍保留自己的内层滚动，避免与整页滚动互相抢滚轮。

### 2.4 输入组件 `ui::input`

- `title_button`：无边框窗口的最小化 / 关闭按钮。
- `underline_drag`：无灰色底、带下划线的数值输入。
- `search`：单行搜索框。
- `switch`：绿色开关（修改即生效）。
- `lock_toggle` 仍在 `table` 中，因为它与表格单元格绑定。

---

## 3. 尺寸与滚动

| 项目 | 改造前 | 改造后 |
|---|---|---|
| 主窗口 | 1440×810 物理像素 | **1560×878 物理像素** |
| 编辑窗口 | 960×600 物理像素 | **1080×675 物理像素** |
| 编辑窗口内容 | 无外层滚动 | `ui::scroll::vertical`，最大高度 `dsize.y - 160` |
| 装备表行高 | 固定两行 | 按文本换行数量自适应 |
| 物品选择列表 | 手写 ScrollArea | `ui::list::pick` |

主窗口的表格仍使用各自的滚动区；基础数值/修行页面内容在 878 高度内完整显示。
如果系统缩放不是 100%，尺寸按物理像素换算为逻辑点，窗口实际物理尺寸保持不变。

---

## 4. 仍可继续拆分

1. `app.rs` 仍有约 4500 行：可把 `draw_basic` / `draw_items` / `draw_members` / `draw_weapons` 拆到 `ui/pages/`。
2. 武器候选列表可迁移到 `ui::list`，把「检测 / 已存在」做成 `Entry` 的附加标签。
3. 可变行高的表格目前是非虚拟化渲染（200 行）；如果后续行数增大，可加行高缓存或可变高度虚拟列表。
4. 基础数值/修行页面可改用统一的 `table` 组件，减少手写行布局。

---

## 5. 结论

改造后界面层有了明确的组件边界：表格、列表、滚动、输入各自独立，页面代码只负责数据与组合。尺寸与滚动行为符合本次需求；`app.rs` 仍然是最大的文件，但已经从「所有 UI 细节」降为「页面状态与组合」。
