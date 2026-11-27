//! What a raw server was asked, one request at a time.

/// What a raw server was asked, one request at a time.
#[derive(Debug, Clone)]
pub(in crate::actions::api) struct Seen {
    /// The request target.
    pub(in crate::actions::api) path: String,
    /// The header names, lowercased, one per header sent.
    pub(in crate::actions::api) names: Vec<String>,
    /// The value of each `user-agent` header sent.
    pub(in crate::actions::api) agents: Vec<String>,
}

impl Seen {
    /// How many headers of this name the request carried.
    pub(in crate::actions::api) fn count(&self, name: &str) -> usize {
        self.names.iter().filter(|sent| *sent == name).count()
    }

    /// Reads a request's head: its target and headers.
    pub(super) fn parse(head: &str) -> Self {
        let mut lines = head.lines();
        let target = lines.next().and_then(|line| line.split(' ').nth(1));
        let headers: Vec<_> =
            lines.filter_map(|line| line.split_once(':')).collect();
        let lower = |name: &str| name.trim().to_ascii_lowercase();
        Self {
            path: target.unwrap_or_default().to_owned(),
            names: headers.iter().map(|(name, _)| lower(name)).collect(),
            agents: headers
                .iter()
                .filter(|(name, _)| lower(name) == "user-agent")
                .map(|(_, value)| value.trim().to_owned())
                .collect(),
        }
    }
}
