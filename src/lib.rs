//! MDHTML Markdown rendered as terminal rows. The caller supplies the width after subtracting its gutter.
use comfy_table::{Cell, CellAlignment, ContentArrangement, LineStyle, Table, TableStyle};
use html2text::{config, render::RichAnnotation};
pub use mdhtml::resolve::CiteStyle;
use mdhtml::{
    Block, Document, Inline, fast5ever::{DOCUMENT, Dom, NodeId, parse_fragment}, parse, plain,
    render::{EncodeNode, checkbox, encode_document_parts_with, encode_document_with, escape_text}, resolve::{BakeOptions, RefsMode, bake_document}
};
use std::{borrow::Cow, sync::LazyLock};
use syntect::{highlighting::ThemeSet, html::highlighted_html_for_string, parsing::SyntaxSet};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

fn escaped(text: &str) -> String {
    let mut s = String::new();
    escape_text(text, &mut s);
    s
}

static SYNTAX: LazyLock<SyntaxSet> = LazyLock::new(SyntaxSet::load_defaults_newlines);
static THEMES: LazyLock<ThemeSet> = LazyLock::new(ThemeSet::load_defaults);

fn theme() -> &'static syntect::highlighting::Theme {
    let name = match std::env::var("COLORFGBG").ok().as_deref().and_then(|s| s.rsplit(';').next()) {
        Some("7" | "15") => "base16-ocean.light", _ => "base16-ocean.dark"
    };
    &THEMES.themes[name]
}

fn code(text: &str, lang: &str) -> Option<String> { highlighted_html_for_string(text, &SYNTAX, SYNTAX.find_syntax_by_token(lang)?, theme()).ok() }

fn sgr(code: &str) -> String { format!("\x1b[{code}m") }

fn rgb(r: u8, g: u8, b: u8) -> String { sgr(&format!("38;2;{r};{g};{b}")) }

/// Unwrapped syntax spans as (SGR prefix, original text). Text offsets include tabs and newlines.
pub fn highlight_spans<'a>(text: &'a str, lang: &str) -> Vec<(String, &'a str)> {
    use syntect::{easy::HighlightLines, highlighting::Style, util::LinesWithEndings};
    let spans = || {
        let mut highlighter = HighlightLines::new(SYNTAX.find_syntax_by_token(lang)?, theme());
        let lines = LinesWithEndings::from(text).map(|line| highlighter.highlight_line(line, &SYNTAX)).collect::<Result<Vec<_>, _>>().ok()?;
        Some(lines.concat().into_iter().map(|(Style { foreground: c, .. }, token)| (rgb(c.r, c.g, c.b), token)).collect())
    };
    spans().unwrap_or_else(|| vec![(String::new(), text)])
}

fn children_html(dom: &Dom, id: NodeId) -> String { dom.children(id).iter().map(|&child| dom.to_html(child)).collect() }

fn table(html: &str, width: u16) -> Option<String> {
    // Use the encoded cell contents: links, footnotes and citations already belong to the document.
    let dom = parse_fragment(html, "div");
    let root = *dom.element_children(DOCUMENT).first()?;
    let mut t = Table::new();
    t.load_style(TableStyle::new().header_separator(LineStyle::none().fill('─').junction('─'))).set_width(width)
        .set_content_arrangement(ContentArrangement::Dynamic);
    let mut caption = String::new();
    for group in dom.element_children(root) {
        let header = match dom.tag(group) {
            Some("caption") => { caption = children_html(&dom, group); continue; } Some("thead") => true, Some("tbody" | "tfoot") => false, _ => continue
        };
        let rows = dom.element_children(group);
        if header && rows.len() > 1 { return None; }
        for row in rows {
            let mut cells = Vec::new();
            for cell in dom.element_children(row) {
                if dom.attr(cell, "rowspan").is_some() || dom.attr(cell, "colspan").is_some() { return None; }
                // Text is never wider than its markup, so only the table wraps it.
                let html = children_html(&dom, cell);
                let text = config::plain_no_decorate().min_wrap_width(1).string_from_read(html.as_bytes(), html.len().max(1)).ok()?;
                cells.push(Cell::new(text.trim_end()).set_alignment(match dom.attr(cell, "align") {
                    Some("right") => CellAlignment::Right, Some("center") => CellAlignment::Center, _ => CellAlignment::Left
                }));
            }
            if header { t.set_header(cells); } else { t.add_row(cells); }
        }
    }
    let text = t.to_string();
    if text.lines().any(|s| s.width() > usize::from(width)) { return None; }
    Some(format!("<div>{caption}<pre>{}</pre></div>", escaped(&text)))
}

fn bake(doc: &mut Document, cite_style: Option<CiteStyle>) -> Result<(), String> {
    bake_document(doc, &BakeOptions { refs: RefsMode::Lenient, links: false, cite_style, ..Default::default() })
}

fn decorate(node: EncodeNode<'_>, html: &str, width: u16) -> Option<String> {
    match node {
        EncodeNode::Block(Block::Heading { .. }) => Some(format!("<strong style=\"color:magenta\">{html}</strong>")),
        EncodeNode::Block(Block::Table { .. }) => table(html, width),
        EncodeNode::Block(Block::List { .. }) => Some(html.replace(checkbox(true), "[x]").replace(checkbox(false), "[ ]")),
        EncodeNode::Block(Block::CodeBlock { lang: Some(lang), text, .. }) => code(text, lang),
        EncodeNode::Inline(Inline::Link { url, children, .. }) if !url.starts_with('#') && plain(children) != *url => {
            Some(format!("{html} ({})", escaped(url)))
        }
        _ => None,
    }
}

fn styled(tags: &[RichAnnotation], text: &str) -> String {
    use RichAnnotation::*;
    let codes: String = tags.iter().map(|tag| match tag {
        Strong => sgr("1"), Emphasis => sgr("3"), Strikeout => sgr("9"), Code => sgr("36"), Link(_) => sgr("4;34"), Image(_) => sgr("2"),
        Colour(c) => rgb(c.r, c.g, c.b), _ => String::new()
    }).collect();
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    if codes.is_empty() { text } else { format!("{codes}{text}{}", sgr("0")) }
}

fn literal(text: &str, width: u16) -> Vec<String> {
    if width == 0 { return vec![]; }
    let clean: String =
        text.chars().filter(|&c| c == '\n' || !c.is_control()).map(|c| if c.width().unwrap_or(0) > usize::from(width) { '�' } else { c }).collect();
    textwrap::wrap(&clean, usize::from(width)).into_iter().map(|s| s.into_owned()).collect()
}

/// Render one complete reply. Each row has no trailing newline and resets its own SGR styles. Resolve citations before layout, including references to a bibliography later in the reply.
pub fn render(source: &str, width: u16) -> Vec<String> { render_with_style(source, width, None) }

/// Render a document using its citation style unless the caller supplies one.
pub fn render_with_style(source: &str, width: u16, cite_style: Option<CiteStyle>) -> Vec<String> {
    if source.is_empty() || width == 0 { return vec![]; }
    let mut doc = parse(source, &Default::default());
    let html = bake(&mut doc, cite_style).and_then(|_| encode_document_with(&doc, &|n, h| Ok(decorate(n, h, width)), true));
    html.map(|h| render_html(&h, width)).unwrap_or_else(|_| literal(source, width))
}

/// Render a notebook HTML fragment without interpreting it as Markdown.
pub fn render_html(html: &str, width: u16) -> Vec<String> {
    let config = config::rich().use_doc_css().unicode_strikeout(false).min_wrap_width(1).allow_width_overflow();
    let Ok(lines) = config.lines_from_read(html.as_bytes(), width.into()) else { return vec![] };
    lines.iter().flat_map(|line| {
            let text: String = line.tagged_strings().map(|span| span.s.as_str()).collect();
            // Nested list and quote prefixes can be wider than the terminal itself.
            if text.width() > usize::from(width) { literal(&text, width) } else { vec![line.tagged_strings().map(|span| styled(&span.tag, &span.s)).collect()] }
        })
        .collect()
}

/// A selectable block's original Markdown, or the collected definitions for the endnotes.
pub struct Section<'a> { pub source: Cow<'a, str>, pub rows: Vec<String>, pub code: bool }

/// Resolve references across the document before laying out each top-level block.
pub fn sections(source: &str, width: u16) -> Vec<Section<'_>> { sections_with_style(source, width, None) }

/// Render selectable sections with an optional override for the document's citation style.
pub fn sections_with_style(source: &str, width: u16, cite_style: Option<CiteStyle>) -> Vec<Section<'_>> {
    if source.is_empty() || width == 0 { return vec![]; }
    let (mut doc, sources) = mdhtml::parse_spanned(source, &Default::default());
    let result = bake(&mut doc, cite_style).and_then(|_| encode_document_parts_with(&doc, &|n, h| Ok(decorate(n, h, width)), true));
    let Ok((parts, endnotes)) = result else { return vec![Section { source: source.into(), rows: literal(source, width), code: false }]; };
    let mut sections: Vec<_> = sources.into_iter().zip(&doc.blocks).zip(parts)
        .map(|((src, b), html)| Section { source: src.into(), rows: render_html(&html, width), code: matches!(b, Block::CodeBlock { .. }) }).collect();
    if !endnotes.is_empty() {
        let definitions = Document { footnotes: doc.footnotes, ..Default::default() };
        sections.push(Section { source: mdhtml::write_md::render_md(&definitions).into(), rows: render_html(&endnotes, width), code: false });
    }
    sections
}

/// Syntax-highlight literal source without interpreting any of it as Markdown.
pub fn highlight(text: &str, language: &str, width: u16) -> Vec<String> {
    if text.is_empty() { return vec![]; }
    let html = code(text, language).unwrap_or_else(|| format!("<pre>{}</pre>", escaped(text)));
    render_html(&html, width)
}
