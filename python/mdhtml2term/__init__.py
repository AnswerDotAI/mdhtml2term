r"""Render MDHTML Markdown, HTML fragments, and source code into width-aware, ANSI SGR-styled terminal rows.

Pass the available terminal width in columns (excluding any gutter) and re-render when the terminal resizes. Returned rows contain text and SGR escape sequences without trailing newlines or cursor movement commands. Passing an unknown `cite_style` to `render` or `sections` raises `ValueError`.

```{python}
md = "# Results\n\nThe **baseline** scored 92%."
rows = render(md, width=72)
secs = sections(md, width=72)
assert rows and len(secs) == 2 and not secs[0].code
```
"""
# - title: Terminal rendering

from .core import __version__

"""## Rendering Markdown

Pass the full document to `render` or `sections` so citations resolve against later `::: bibliography` blocks and footnote numbering stays consistent across blocks. Both inherit the document's citation style unless you override `cite_style` with `'numeric'` or `'author-year'`.
"""

from .core import render, sections, Section

"""## HTML and code

Use `render_html` for standalone HTML fragments such as notebook outputs, `highlight` for wrapped code rows, and `highlight_spans` for unwrapped `(sgr_prefix, text)` pairs.
"""

from .core import render_html, highlight, highlight_spans

__all__ = ["render", "sections", "Section", "render_html", "highlight", "highlight_spans"]
