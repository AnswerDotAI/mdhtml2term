#[pyo3::pymodule]
mod core {
    use mdhtml2term::CiteStyle;
    use pyo3::{exceptions::PyValueError, prelude::*};

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> { m.add("__version__", env!("CARGO_PKG_VERSION")) }

    fn style(name: Option<&str>) -> PyResult<Option<CiteStyle>> { name.map(CiteStyle::parse).transpose().map_err(PyValueError::new_err) }

    /// Markdown and rendered terminal rows for a selectable block.
    #[pyclass(module = "mdhtml2term.core", frozen, get_all)]
    struct Section {
        /// Original Markdown for a source block, or GitHub Markdown for the collected footnotes.
        source: String,
        /// Rendered ANSI SGR-styled terminal rows without trailing newlines.
        rows: Vec<String>,
        /// `True` when this block is a code block.
        code: bool,
    }

    /// Render a complete Markdown document into width-aware ANSI SGR-styled terminal rows.
    ///
    /// Pass the full `source` document and available terminal `width` in columns (excluding any gutter) so citations resolve against `::: bibliography` blocks and footnote numbers stay consistent. Pass `cite_style='numeric'` or `cite_style='author-year'` to override the document's citation style (invalid values raise `ValueError`).
    #[pyfunction(signature = (source, width, *, cite_style=None))]
    fn render(source: &str, width: u16, cite_style: Option<&str>) -> PyResult<Vec<String>> {
        Ok(mdhtml2term::render_with_style(source, width, style(cite_style)?))
    }

    /// Render a Markdown document into selectable `Section` blocks with Markdown source and ANSI rows.
    ///
    /// Collected footnote definitions appear as a final `Section` with GitHub Markdown as its source. Pass `cite_style='numeric'` or `cite_style='author-year'` to override the document's citation style (invalid values raise `ValueError`).
    #[pyfunction(signature = (source, width, *, cite_style=None))]
    fn sections(source: &str, width: u16, cite_style: Option<&str>) -> PyResult<Vec<Section>> {
        Ok(mdhtml2term::sections_with_style(source, width, style(cite_style)?).into_iter()
            .map(|s| Section { source: s.source.into_owned(), rows: s.rows, code: s.code }).collect())
    }

    /// Render a standalone HTML fragment (such as a notebook cell output) into ANSI terminal rows wrapped to `width` columns without interpreting Markdown.
    #[pyfunction]
    fn render_html(html: &str, width: u16) -> Vec<String> { mdhtml2term::render_html(html, width) }

    /// Syntax-highlight literal source code `text` in `language` as ANSI terminal rows wrapped to `width` columns.
    #[pyfunction]
    fn highlight(text: &str, language: &str, width: u16) -> Vec<String> { mdhtml2term::highlight(text, language, width) }

    /// Return unwrapped `(sgr_prefix, original_text)` spans for `text` in `language`, preserving tabs and newlines for editors.
    #[pyfunction]
    fn highlight_spans<'a>(text: &'a str, language: &str) -> Vec<(String, &'a str)> { mdhtml2term::highlight_spans(text, language) }
}
