use crate::tui::ratatui_md::style::patch::StyledSpan;

#[derive(Default)]
pub(crate) struct CodeHighlighter {
    #[cfg(feature = "fenced-code-highlight")]
    highlighter: Option<syntect::easy::HighlightLines<'static>>,
}

impl CodeHighlighter {
    pub const fn supports_highlight() -> bool {
        cfg!(feature = "fenced-code-highlight")
    }

    pub fn is_active(&self) -> bool {
        #[cfg(feature = "fenced-code-highlight")]
        {
            self.highlighter.is_some()
        }
        #[cfg(not(feature = "fenced-code-highlight"))]
        {
            false
        }
    }

    pub fn start(&mut self, lang_token: &str) {
        #[cfg(feature = "fenced-code-highlight")]
        {
            use tracing::{debug, instrument, warn};

            #[instrument(level = "trace", skip(this))]
            fn start_inner(this: &mut CodeHighlighter, lang_token: &str) {
                if let Some(highlighter) =
                    crate::tui::ratatui_md::syntect_support::highlighter_for_token(lang_token)
                {
                    debug!("Starting code block with syntax: {:?}", lang_token);
                    this.highlighter = Some(highlighter);
                } else {
                    warn!("Could not find syntax for code block: {:?}", lang_token);
                    this.highlighter = None;
                }
            }

            start_inner(self, lang_token);
        }
        #[cfg(not(feature = "fenced-code-highlight"))]
        {
            let _ = lang_token;
        }
    }

    pub fn clear(&mut self) {
        #[cfg(feature = "fenced-code-highlight")]
        {
            self.highlighter = None;
        }
    }

    pub fn highlight_line(&mut self, line: &str) -> Vec<StyledSpan> {
        #[cfg(feature = "fenced-code-highlight")]
        {
            let Some(highlighter) = &mut self.highlighter else {
                return Vec::new();
            };
            crate::tui::ratatui_md::highlight::syntect_spans::syntect_highlight_line_to_spans(
                highlighter,
                line,
            )
        }
        #[cfg(not(feature = "fenced-code-highlight"))]
        {
            let _ = line;
            Vec::new()
        }
    }
}
