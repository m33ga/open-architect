//! Model Context Protocol server of Open Architect.
//!
//! Decision D-09: the server is built on the official `rmcp` SDK and maps MCP
//! tools one to one onto `oa-app` commands and queries. It runs over stdio in
//! the command line process and over loopback Streamable HTTP inside the
//! desktop process. The server arrives with milestone M3.
//!
//! Today the crate only provides [`Implementation`], the identity the server
//! will announce during MCP initialisation.
//!
//! Layering: depends only on `oa-app`. It is a front end adapter and must not
//! be a dependency of any core crate.

/// Name and version announced to MCP clients.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implementation {
    /// Machine readable server name.
    pub name: &'static str,
    /// Human readable title.
    pub title: &'static str,
    /// Server version, equal to the application version.
    pub version: &'static str,
}

impl Implementation {
    /// Returns the identity of this server build.
    pub const fn current() -> Self {
        let app = oa_app::AppInfo::current();
        Self {
            name: "open-architect",
            title: app.name,
            version: app.version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Implementation;

    #[test]
    fn identity_matches_the_application() {
        let server = Implementation::current();
        let app = oa_app::AppInfo::current();
        assert_eq!(server.name, "open-architect");
        assert_eq!(server.title, app.name);
        assert_eq!(server.version, app.version);
    }
}
