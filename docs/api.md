---
title: API
description: Render Markdown, HTML fragments, and syntax-highlighted code as ANSI terminal rows
module: mdhtml2term
---

`mdhtml2term` renders MDHTML Markdown, HTML fragments, and source code into width-aware, ANSI SGR-styled terminal rows. Pass the available terminal width in columns (excluding any gutter) and re-render when the terminal resizes. Returned rows contain text and SGR escape sequences without trailing newlines or cursor movement commands.

## Rendering Markdown

Pass the full document to `render` or `sections` so citations can resolve against a later `::: bibliography` block and footnote numbering stays consistent across blocks. Both functions inherit the document's citation style unless you override `cite_style` with `'numeric'` or `'author-year'`.

```python
md = "# Results\n\nThe **baseline** scored 92%."
print(*render(md, width=72), sep="\n")

for sec in sections(md, width=72):
    print(sec.code, len(sec.rows), sec.source)
```

{{< doc render >}}

{{< doc sections >}}

Each `Section` exposes `.source` (the original Markdown), `.rows` (its rendered ANSI terminal lines), and `.code` (whether the block is a code block). Collected footnote definitions appear as a final section.

{{< doc Section >}}

## HTML and code

Use `render_html` for standalone HTML fragments such as notebook cell outputs. Use `highlight` for wrapped, syntax-highlighted code rows, or `highlight_spans` for unwrapped `(sgr_prefix, text)` pairs that preserve tabs and newlines in an editor.

{{< doc render_html >}}

{{< doc highlight >}}

{{< doc highlight_spans >}}
