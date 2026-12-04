pub(crate) struct WorkspaceWindow {
    title: String,
}

pub(crate) struct Workspace {
    pub(crate) windows: Vec<WorkspaceWindow>,
    pub(crate) active_window: usize,
}

impl Workspace {
    pub(crate) fn new() -> Self {
        Self {
            active_window: 0,
            windows: vec![WorkspaceWindow {
                title: "Window 1".into(),
            }],
        }
    }

    pub(crate) fn create_window(&mut self, title: String) {
        let length = self.windows.len();
        self.windows.insert(length, WorkspaceWindow { title });
        self.active_window = length;
    }

    pub(crate) fn active_window_title(&self) -> &str {
        &self.windows[self.active_window].title.as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_window_selects_new_window() {
        let mut workspace = Workspace {
            active_window: 0,
            windows: vec![WorkspaceWindow {
                title: "first".into(),
            }],
        };

        assert_eq!(workspace.active_window, 0);

        workspace.create_window("second".to_string());
        assert_eq!(workspace.windows.len(), 2);
        assert_eq!(workspace.active_window, 1);
        assert_eq!(workspace.windows[workspace.active_window].title, "second");
    }
}
