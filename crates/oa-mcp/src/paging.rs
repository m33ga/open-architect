//! Pagination of list results (FR-MCP-013): an opaque cursor and a page
//! size of 100 items unless the call asks for another `limit`.

use oa_render::{base64_decode, base64_encode};

use crate::error::{ToolError, ToolResult};

/// Default page size.
pub const DEFAULT_LIMIT: usize = 100;
/// Largest page size a call may ask for.
pub const MAX_LIMIT: usize = 1000;

const PREFIX: &str = "oa-page:";

/// Where a page starts and how long it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Page {
    /// Index of the first item.
    pub offset: usize,
    /// Number of items.
    pub limit: usize,
}

impl Page {
    /// The page a call asks for.
    ///
    /// # Errors
    ///
    /// Fails for a cursor this server did not issue or a limit out of range.
    pub(crate) fn of(cursor: Option<&str>, limit: Option<usize>) -> ToolResult<Self> {
        let limit = limit.unwrap_or(DEFAULT_LIMIT);
        if !(1..=MAX_LIMIT).contains(&limit) {
            return Err(ToolError::new(format!(
                "limit must be between 1 and {MAX_LIMIT}"
            )));
        }
        let offset = match cursor.filter(|c| !c.is_empty()) {
            None => 0,
            Some(cursor) => base64_decode(cursor)
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|text| text.strip_prefix(PREFIX).and_then(|n| n.parse().ok()))
                .ok_or_else(|| {
                    ToolError::new(
                        "cursor is not a cursor this server returned; pass the `next_cursor` of \
                         the previous page unchanged, or omit it for the first page",
                    )
                })?,
        };
        Ok(Self { offset, limit })
    }

    /// The items of this page and the cursor of the next one.
    pub(crate) fn apply<T>(self, items: Vec<T>) -> (Vec<T>, Option<String>) {
        let total = items.len();
        let page: Vec<T> = items
            .into_iter()
            .skip(self.offset)
            .take(self.limit)
            .collect();
        let end = self.offset + page.len();
        let next = (end < total).then(|| base64_encode(format!("{PREFIX}{end}").as_bytes()));
        (page, next)
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_LIMIT, Page};

    /// FR-MCP-013: pages of 100 with an opaque cursor.
    #[test]
    fn fr_mcp_013_pages_and_cursors() {
        let items: Vec<usize> = (0..250).collect();
        let first = Page::of(None, None).unwrap();
        assert_eq!(first.limit, DEFAULT_LIMIT);
        let (page, next) = first.apply(items.clone());
        assert_eq!(page.len(), 100);
        let next = next.unwrap();
        assert!(!next.contains("100"), "the cursor is opaque");
        let (page, next) = Page::of(Some(&next), None).unwrap().apply(items.clone());
        assert_eq!(page[0], 100);
        let (page, last) = Page::of(next.as_deref(), Some(200)).unwrap().apply(items);
        assert_eq!(page.len(), 50);
        assert_eq!(last, None);
        assert!(Page::of(Some("garbage"), None).is_err());
        assert!(Page::of(None, Some(0)).is_err());
    }
}
