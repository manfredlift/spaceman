//! Wire format for a workspace's display preferences. Keep scalars backward compatible.
use crate::DisplaySelector;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum WorkspaceMonitor {
    One(String),
    Ordered(Vec<String>),
}

impl WorkspaceMonitor {
    #[must_use]
    pub fn entries(&self) -> &[String] {
        match self {
            Self::One(entry) => std::slice::from_ref(entry),
            Self::Ordered(entries) => entries,
        }
    }

    #[must_use]
    pub fn selector(&self) -> DisplaySelector {
        match self {
            Self::One(entry) => DisplaySelector::parse(entry),
            Self::Ordered(entries) => DisplaySelector::Ordered(entries.clone()),
        }
    }

    /// Explicit edits only. Keep roles and disconnected desks in their original
    /// order. With no connected match for the requested value (e.g. CLI),
    /// retain that literal as the new preference.
    #[must_use]
    pub fn moved<'a>(&self, chosen: &str, connected_id: impl Fn(&str) -> Option<&'a str>) -> Self {
        let Self::Ordered(entries) = self else {
            return Self::One(chosen.to_owned());
        };
        let first = connected_id(chosen).unwrap_or(chosen);
        let mut next = vec![first.to_owned()];
        for entry in entries {
            if (matches!(entry.as_str(), "main" | "secondary") || connected_id(entry).is_none())
                && !next.contains(entry)
            {
                next.push(entry.clone());
            }
        }
        if next.len() == 1 {
            Self::One(first.to_owned())
        } else {
            Self::Ordered(next)
        }
    }
}

impl From<&str> for WorkspaceMonitor {
    fn from(value: &str) -> Self {
        Self::One(value.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WorkspaceId, Workspaces, config::Config};

    const X: &str = "AAAAAAAA-0000-0000-0000-000000000000";
    const Y: &str = "BBBBBBBB-0000-0000-0000-000000000000";

    #[test]
    fn monitor_config_and_state_round_trip() {
        let parse = |value: &str| {
            Config::parse(&format!(
                "version = 1\n[[workspaces]]\nworkspace = 2\nmonitor = {value}"
            ))
        };
        for bad in [
            "[]",
            "['']",
            "['main', '  ']",
            "['main', 5]",
            "[['main']]",
            "false",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        let mut workspaces = Workspaces::default();
        parse("'secondary'")
            .unwrap()
            .configure_workspaces(&mut workspaces);
        assert_eq!(
            workspaces.assignment(WorkspaceId::TWO),
            &DisplaySelector::Secondary
        );
        let old = serde_json::to_string(&workspaces.state()).unwrap();
        let config = parse(&format!("['{X}', '{Y}']")).unwrap();
        config.configure_workspaces(&mut workspaces);
        workspaces.restore(serde_json::from_str(&old).unwrap());
        workspaces.switch(WorkspaceId::TWO);
        let saved = serde_json::to_string(&workspaces.state()).unwrap();
        let mut restored = Workspaces::default();
        config.configure_workspaces(&mut restored);
        restored.restore(serde_json::from_str(&saved).unwrap());
        let selector = DisplaySelector::Ordered(vec![X.into(), Y.into()]);
        assert_eq!(restored.assignment(WorkspaceId::TWO), &selector);
        assert_eq!(restored.active_for(&selector), Some(WorkspaceId::TWO));
    }

    #[test]
    fn monitor_moves_preserve_the_other_desk_and_roles() {
        let list = |items: &[&str]| {
            WorkspaceMonitor::Ordered(items.iter().map(|s| s.to_string()).collect())
        };
        let desk_b = |entry: &str| match entry {
            Y | "Studio Display" | "secondary" => Some(Y),
            "third" | "Z" => Some("Z"),
            _ => None,
        };
        let spec = list(&[X, Y, "Studio Display", X, "secondary", "main", "secondary"]);
        let moved = spec.moved("third", desk_b);
        assert_eq!(moved, list(&["Z", X, "secondary", "main"]));
        assert_eq!(
            moved.moved(X, |key| (key == X).then_some(X)),
            list(&[X, "Z", "secondary", "main"])
        );
        assert_eq!(list(&[X, Y]).moved("Z", desk_b), list(&["Z", X]));
        assert_eq!(
            list(&[Y, "Studio Display"]).moved("Z", desk_b),
            WorkspaceMonitor::from("Z")
        );
        assert_eq!(
            WorkspaceMonitor::from("main").moved("secondary", desk_b),
            WorkspaceMonitor::from("secondary")
        );
    }
}
