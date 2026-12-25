# 贡献

欢迎每个人通过开设 issue、提供反馈、添加和改进内容或分享新发现来贡献。在本文档中，你将找到一系列关于如何贡献的指南。

## Issues

Issue 跟踪器是我们讨论需要做什么以及如何做的场所。你也可以[按标签](https://github.com/gbdev/pandocs/labels)浏览它们。

### [看板](https://github.com/gbdev/pandocs/projects/1)

我们在此仓库的"项目"标签页上使用"看板"来组织和优先处理 issue。

关于任务组织方式的一些说明：

**分类**：这里的 issue 仍处于"征求意见"阶段。讨论正在进行中，或者没有足够的信息来推进。欢迎你加入讨论，提供参考并提出解决方案。

**待办**：这里的任务已准备好开始。应该有所有需要的信息来处理 PR 以实现这些 issue 的解决方案。任何人都可以承担这些 issue 并为这些任务发送 PR。

## 部署

查看 [DEPLOY](DEPLOY.md) 文档，了解如何运行 Pan Docs 的本地副本。

## 社区

有[各种社区频道](https://gbdev.io/chat.html)，你可以在那里直接与维护者和其他贡献者聊天。

## Git

请尽量遵循以下指南：

- 提交信息应该有意义，避免"Update XXX.md"。请描述你更改了什么、如何更改以及**为什么**更改。你也可以使用 PR 消息添加详细信息。
- 维护者：请 rebase 或 squash PR，不要创建合并提交。避免在 `master` 的历史记录中留下格式/错别字等提交。

无论如何，维护者都会介入，审查你的更改，并在必要时在你的分支上提交，以帮助你完成准备 PR 的过程。

## 特殊标记

Pan Docs 使用自定义的 mdBook 预处理器和渲染器来启用一些特殊标记：

### 自定义容器

这些模仿了 Vuepress 的[自定义容器](https://vuepress.vuejs.org/guide/markdown.html#custom-containers)功能。

```markdown
  :::type HEADING

  Content

  :::
```

这些被渲染为"信息框"。

- `type` 必须是 `tip`、`warning` 或 `danger`。
- `HEADING` 可以包含空格，将成为框的标题。它应该是 `Warning`、`Tip` 或其他能说明框内容的标题。
- 两个 `:::` 行**必须**被空行包围，否则它们不会被处理。

例如：

```markdown
:::tip SCOPE

这里的信息针对自制软件开发。
模拟器开发者可能也会对 [Game Boy: Complete Technical Reference](https://gekkio.fi/files/gb-docs/gbctr.pdf) 文档感兴趣。

:::
```

将渲染为

<img src=".github/example_container.png"></img>

### 内部链接

```markdown
[VRAM Sprite Attribute Table (OAM)](<#VRAM Sprite Attribute Table (OAM)>)
[Palettes](<Palettes.md#Palettes>)
```

由于 Pan Docs 包含大量内部引用，而且获取实际的锚点有些繁琐，因此内部链接受到特殊处理。URL 仅以井号开头的链接符合条件；其余的（伪）URL 被视为节名称（纯文本），并且链接指向该节。

请注意，尖括号[仅在 URL 中有空格时才需要](https://spec.commonmark.org/0.29/#example-485)。

实际上，这意味着链接到一节就像在 URL 字段中复制粘贴其名称一样简单，在前面加上 `#`，如果名称包含空格，则用 `<>` 包裹所有内容。

也可以显式指定目标文件；如果同一名称出现多次，则这是必需的。

### 位分解表

通常，一个字节的各个位，或集合中的各个字节，编码不同的信息。
（例如，OAM 中的"属性"字节、所有 APU 寄存器等。）
为了描述这些情况，我们使用自定义语法和列表的混合：

```markdown
{{#bits 8 >
	"Attributes"  7:"Priority" 6:"Y flip" 5:"X flip" 4:"DMG palette" 3:"Bank" 2-0:"CGB palette";
}}

- **Priority**: `0` = 否, `1` = BG 和 Window 颜色 1-3 覆盖此 OBJ
- **Y flip**: `0` = 正常, `1` = 整个 OBJ 垂直镜像
- **X flip**: `0` = 正常, `1` = 整个 OBJ 水平镜像
- **DMG palette** *\[仅限非 CGB 模式\]*: `0` = OBP0, `1` = OBP1
- **Bank** *\[仅限 CGB 模式\]*: `0` = 在 VRAM bank 0 中获取 tile, `1` = 在 VRAM bank 1 中获取 tile
- **CGB palette** *\[仅限 CGB 模式\]*: 使用 OBP0-7
```

- `{{#bits}}` 标签可以跨越多行以提高可读性。
  它必须以其"宽度"开始，即应该有多少位（列），以及"方向"，即列应该按升序 `<` 还是降序 `>` 排列。
  然后是一个*行*列表，用分号 `;` 分隔（允许尾随一个）。

  每行以其名称开始，名称必须用双引号括起来（以允许其中包含空格）。
  如果名称为空，则所有行的名称必须为空；这将完全删除"标题"列。

  然后，有一个*字段*列表，用空格分隔：首先是其位范围（例如 `3` 等同于 `3-3`），然后是其名称，也用双引号括起来。

  字段名称应简洁，否则表格可能会溢出，尤其是在手机上。

  （注意：可以通过在第一个大括号前放置反斜杠来转义标签：`\{{#bits ...}}`；这使得标签不被处理。）

- 列表必须记录所有带名称的字段。
  每个条目必须首先包含名称，然后是方括号 `[]` 之间的任何"使用说明"（通常是可用性，或"如果...则忽略"的说明），然后是括号之间的读/写性。
  然后是冒号和字段描述。

  关于格式：
  - 名称必须是**粗体**，因为它是非常重要的信息。
  - 除了名称之外，初始冒号之前的所有内容必须是*斜体*。
  - 字段的任何值都应放在 `等宽/代码块` 中；这确保它们脱颖而出。
  - 如果没有使用说明，则可以省略。
  - 为了可读性，如果所有字段的读/写性相同，则必须在列表中省略，但应在节名称或正文中说明。

表格[被认为是](https://github.com/gbdev/pandocs/issues/318)表示此信息的最佳方式，但 Markdown 不支持 `colspan`，因此开发了一种简写语法。

## 文档风格

### 1. 伪代码

- 赋值：:=
- 比较：=, ≠, <, >, ≤, ≥
- 算术：+, −, ×, ∕, mod
- 向下/向上取整：⌊, ⌋, ⌈, ⌉。     a :=    ⌊b⌋    + ⌈c⌉
- 逻辑：and, or, not
- 求和、乘积：Σ Π

参考：
1. https://www.cs.cornell.edu/courses/cs482/2003su/handouts/pseudocode.pdf
2. https://blog.usejournal.com/how-to-write-pseudocode-a-beginners-guide-29956242698
3. https://cs.wmich.edu/gupta/teaching/cs3310/sp18cs3310web/lecture%20notes%20cs3310/PseudocodeBasics.pdf
4. https://en.wikipedia.org/wiki/Pseudocode#Mathematical_style_pseudocode

### 2. 单位和前缀：

- 字节使用二进制前缀（Ki, Mi）。例如：
  ```
  1 MiB = 2^20 bytes = 1,048,576 bytes
  1 KiB = 2^10 bytes = 1,024 bytes
  ```
- 与前缀一起使用时，将字节缩写为"B"。即使与前缀一起使用，也要将位拼写为"bits"，以避免歧义。当用作单位后缀时，单位名称总是单数，所以应该是"20 kbit"，而不是"20 kbits"。（此外，"bytes"作为单词是可以的，就像"30 meters"是谈论该长度的有效方式一样。但"Mbyte"之类的应该消失。）
- 十六进制值是大写的，并以 `$` 为前缀：例如 `$ABCD`。为了防止混乱，当从上下文中清楚地知道数字是十六进制时，不要为十六进制数使用前缀。例如，地址和操作码列表。在这些情况下，即使对于较小的数字也要补零：`0000-3FFF` 而不是 `0-3FFF`。
- 数字和单位之间加空格（ISO）。
- 小数必须用小数点而不是逗号书写。
- 二进制数必须附带"binary"一词。
- 其他单位（如赫兹）可以使用十进制前缀（K = 1000, M = 1000000）

参考：
- https://superuser.com/questions/938234/size-of-files-in-windows-os-its-kb-or-kb#comment1275467_938259

讨论：
- [#76](https://github.com/gbdev/pandocs/issues/76), [#55](https://github.com/gbdev/pandocs/issues/55)

### 3. 8 bits / 8-bit

- "8 bits" 和 "8-bit" 在英语中有不同的用法。前者用于谈论数量（"a byte has 8 bits"），而后者用作形容词（"8-bit bytes are nowadays standard"）。"8bit" 显然是错误的，"8 bit" 同样不正确。

讨论：
- [#102](https://github.com/gbdev/pandocs/issues/102)

### 4. 水平消隐间隔、垂直消隐间隔

- VBlank, HBlank，不是 V-Blank/H-Blank 或 Vblank/Hblank

讨论：
- [#94](https://github.com/gbdev/pandocs/issues/94)

### 5. 提及型号

我们使用游戏机代号，所以：

- DMG
- SGB
- MGB (Game Boy Pocket)
- SGB2 (Super Game Boy 2)
- CGB (Game Boy Color)
- AGB (Game Boy Advance)

### 6. 某些术语的间距和连字符

- "tile map"，不是 "tilemap"
- "wavelength"，不是 "wave length"（[#350 (comment)](https://github.com/gbdev/pandocs/pull/350#discussion_r709713631)）

### 7. 数值范围

这些应该写出来（1 到 42），或使用"n-dash" `–`（也可以写成 HTML 实体 `&ndash;`）。

讨论：
- [#341 (comment)](https://github.com/gbdev/pandocs/pull/341#discussion_r708681099)

### 8. 节标题

节标题不应使用标题大小写。

内存描述（通常是寄存器）的节标题还应遵循以下规则以保持一致性。

格式如下：`Address{–range} — {REG_NAME {(When)}:} Description {[read-only]|[write-only]}`。
大括号之间的所有部分都是可选的，根据需要。
请注意，第二个破折号是 em-dash `&mdash;`，不是普通的破折号/连字符 `-`。

示例：
- 014D — Header Checksum
- 014E–014F — ROM Checksum
- FF47 — BGP (Non-CGB Mode Only): BG Palette Data
- FF51 — HDMA1 (CGB Mode Only): New DMA Source (High) \[write-only\]

多个寄存器必须作为内存范围处理，`REG_NAME` 和 `Description` 必须是逗号分隔的列表，视需要而定。
（预期所有描述的寄存器的 `When` 和 `rd-o/wr-o` 都是相同的。）

示例：
- 0104–0133 — Nintendo Logo
- FF51–FF52 — HDMA1, HDMA2 (CGB Mode only): New DMA Source (High, Low) \[write-only\]

因此，描述不应在上述列表的分隔符之外使用逗号。

提供了一个便利功能，用于链接到节，甚至跨文件：任何 URL 仅为锚点的链接都将转换为指向该节的实际链接。
例如，`[sample link text](<#014B — Old licensee code>)` 将自动转换为 `[sample link text](The_Cartridge_Header.html#014b--old-licensee-code)`。
对缺失节的引用将保持原样，模糊的引用将任意解决（这最终应该改变）。
（请注意，此处使用尖括号 `<>` 是[CommonMark 功能](https://spec.commonmark.org/0.30/#link-destination)，以允许链接目标中包含空格。）

## SVG

### 理由

Pan Docs 中图表的首选格式是 SVG。
- ASCII、Unicode 或纯文本图表不可访问（屏幕阅读器等）
- "光栅"图像无法缩放，例如其中的文本无法选择。
- 此外，光栅图像在没有额外"源"文件（例如 XCF 或 PSD 文件）的情况下可能难以进行后期编辑。
- 最后，SVG 可以动态设置样式，从而更好地集成到页面中。

### 指南

SVG 可以使用许多程序创建：[Inkscape](https://inkscape.org)、文本编辑器（[SVG 只是 XML 文档！](https://developer.mozilla.org/en-US/docs/Web/SVG)）等。

**警惕"图像到 SVG 转换器"**，因为它们往往只是将光栅图像嵌入到 SVG 文档中，这通常会生成更大的文件，而没有 SVG 预期的任何好处。

"光栅"图像，如 PNG、JPEG、BMP 等，存储像素。
SVG（以及更一般的"矢量"图形）则包含绘制形状的命令。
因此，并且由于计算机不擅长识别形状，**从前者转换为后者必须在很大程度上从头开始手工完成**。
（另一方面，这也是检查图表可以带来哪些改进的好时机！）

### 动态样式的 SVG

一个很好的参考是[此提交](https://github.com/gbdev/pandocs/commit/be820673f71c8ca514bab4d390a3004c8273f988#diff-806f4be9ec1ba99e972f48151ca8a3f19d3048a7dbe6f39853dff85ee01806e6)。
（注意：只需要考虑新的 SVG 文件和对 `src/pixel_fifo.md` 的修改。其余的是清理和管道。）
如果你不确定并想检查某些内容，查看该示例可能是个好主意。

SVG 可以通过两种方式显示在页面中：从 `<img>` 标签链接，或通过 `<svg>` 标签直接嵌入 HTML 文档中。
[由于技术原因](https://stackoverflow.com/questions/18434094/how-to-style-svg-with-external-css)，使用前者方法显示时，SVG 无法访问父文档的样式表。

主题更改样式的方式是使用 [CSS 变量](https://developer.mozilla.org/en-US/docs/Web/CSS/--*)，具体来说是[所有这些](https://github.com/rust-lang/mdBook/blob/d22299d9985eafc87e6103974700a3eb8e24d73d/src/theme/css/variables.css#L11-L210)。
这些变量可以在 SVG 的样式表中重复使用，以使其在选择新主题时自动更新其样式，但这需要将 SVG 嵌入页面中才能访问这些变量。

#### 操作方法

理论上，将 SVG 直接粘贴到 Markdown 文档中是可行的。
然而，这会大大增加其大小，从而妨碍导航；这也使得 SVG 无法单独查看和编辑。
出于这些原因，首选使用 mdBook 的["include"机制](https://rust-lang.github.io/mdBook/format/mdbook.html#including-files)。

首先，创建 SVG 文件本身；有关一般指导，请参见上文。
要使 SVG 动态设置样式，你可能需要在文本编辑器中打开它并手动更改。
直接在 `<svg>` 标签中找到 `<defs>` 元素，然后找到其中的 `<style>` 标签。
如果不存在，请根据需要创建它们。

现在，添加 CSS 规则来设置元素的样式（尽管 SVG 中的 CSS 影响[不同的属性](https://developer.mozilla.org/en-US/docs/Web/SVG/Attribute)，所以[某些属性有不同的名称](https://developer.mozilla.org/en-US/docs/Web/SVG/Attribute/fill#text)）。
你可以像平常一样向元素添加类和/或 ID，并在 CSS 选择器中使用它们。

完成后，你必须确保文件在开始的 `<svg>` 标签之后**没有空行**（空格不算）。
任何空行都会破坏 Markdown 标记，并可能产生 broken image。
此外，记住开始的 `<svg>` 标签在哪一行，以便下一步使用。

然后，添加一个指令来嵌入文件的内容，例如 `{{#include imgs/ppu_modes_timing.svg:2:}}`。
将 `imgs/ppu_modes_timing.svg` 替换为从 `src/` 文件夹到 SVG 的路径，将 `2` 替换为开始的 `<svg>` 标签所在的行号。

关于指令放置的警告：如果它被空行包围，图像将位于任何段落之外，位于文档的主流程中。
但是，如果它与文本行相邻，则可能会放置在段落内，这可能不是你想要的。
