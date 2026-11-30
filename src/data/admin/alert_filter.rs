//! What the list of alerts shows.

pub const PAGE_SIZE: i64 = 20;

/// Values of `type` in the API and their name; empty for all.
pub const KINDS: [(&str, &str); 4] = [
    ("", "Toutes"),
    ("stockout_risk", "Rupture"),
    ("overstock", "Surstock"),
    ("delivery_delay_risk", "Retard de livraison"),
];

pub const SEVERITIES: [(&str, &str); 4] = [
    ("", "Gravité : toutes"),
    ("critical", "Critiques"),
    ("warning", "Attention"),
    ("info", "Informations"),
];

pub const STATUSES: [(&str, &str); 3] = [
    ("open", "Ouvertes"),
    ("resolved", "Résolues"),
    ("all", "Toutes"),
];

#[derive(Clone, Copy, PartialEq)]
pub struct Filter {
    pub kind: &'static str,
    pub severity: &'static str,
    pub status: &'static str,
    /// From 0.
    pub page: i64,
}

impl Default for Filter {
    fn default() -> Self {
        Self {
            kind: "",
            severity: "",
            status: "open",
            page: 0,
        }
    }
}

impl Filter {
    /// Query string of `GET /alerts` for `limit` alerts of the page.
    pub fn query(&self, limit: i64) -> String {
        let mut query = format!(
            "status={}&limit={limit}&offset={}",
            self.status,
            self.page * PAGE_SIZE
        );
        for (name, value) in [("type", self.kind), ("severity", self.severity)] {
            if !value.is_empty() {
                query.push_str(&format!("&{name}={value}"));
            }
        }
        query
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_query_of_a_page() {
        assert_eq!(Filter::default().query(20), "status=open&limit=20&offset=0");
        let filter = Filter {
            kind: "overstock",
            severity: "warning",
            status: "all",
            page: 2,
        };
        assert_eq!(
            filter.query(20),
            "status=all&limit=20&offset=40&type=overstock&severity=warning"
        );
    }
}
