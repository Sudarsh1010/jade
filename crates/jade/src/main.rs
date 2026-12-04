mod workspace;
use std::path::PathBuf;

use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        label::Label,
    },
    *,
};

use crate::workspace::Workspace;

actions!(mainLayout, [OpenProject, OpenWindow]);

struct MainLayout {
    path: Option<PathBuf>,
    focus_handle: FocusHandle,
    workspace: Workspace,
}

fn init_keybinds(cx: &mut App) {
    cx.bind_keys([KeyBinding::new(
        if cx.platform_info().is_mac() {
            "cmd-o"
        } else {
            "ctrl-o"
        },
        OpenProject,
        None,
    )]);

    cx.bind_keys([KeyBinding::new("ctrl-b c", OpenWindow, None)]);
}

impl MainLayout {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        MainLayout {
            path: None,
            focus_handle,
            workspace: Workspace::new(),
        }
    }

    fn on_open_project(&mut self, _: &OpenProject, _: &mut Window, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            multiple: false,
            directories: true,
            prompt: None,
        });

        cx.spawn(async move |this, cx| {
            let mut paths = match receiver.await {
                Err(error) => {
                    eprintln!("Failed to receive path picker result: {error:?}");
                    return;
                }
                Ok(Err(error)) => {
                    eprintln!("Path picker failed: {error:?}");
                    return;
                }
                Ok(Ok(None)) => return,
                Ok(Ok(Some(paths))) => paths,
            };

            if paths.len() != 1 {
                eprintln!("Expected exactly one directory, got {}", paths.len());
                return;
            }

            let path = match paths.pop() {
                Some(path) => path,
                None => return,
            };

            let _ = this.update(cx, |layout, cx| {
                layout.path = Some(path);
                cx.notify();
            });
        })
        .detach();
    }

    fn on_open_window(&mut self, _: &OpenWindow, _: &mut Window, cx: &mut Context<Self>) {
        self.workspace
            .create_window(format!("Window {}", self.workspace.windows.len() + 1));
        cx.notify();
    }
}

impl Render for MainLayout {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path = match &self.path {
            Some(p) => &p.display().to_string(),
            None => "No project open",
        };

        div()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::on_open_project))
            .on_action(cx.listener(Self::on_open_window))
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new(path))
            .child(Label::new(self.workspace.active_window_title()))
            .child(
                Button::new("hello")
                    .primary()
                    .label("Click me")
                    .on_click(|_, _, _| println!("Clicked!")),
            )
    }
}

impl Focusable for MainLayout {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        init_keybinds(cx);
        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| MainLayout::new(window, cx))
        })
        .expect("failed to open window");
    });
}

#[cfg(test)]
mod tests {
    use super::{MainLayout, init_keybinds};
    use gpui_kit::{AppContext, TestAppContext, WindowOptions, init, open_window};

    #[gpui_kit::test]
    fn ctrl_b_c_keeps_one_desktop_window(cx: &mut TestAppContext) {
        let (window_handle, layout) = cx.update(|app| {
            init(app);
            init_keybinds(app);
            open_window(WindowOptions::default(), app, |window, cx| {
                cx.new(|cx| MainLayout::new(window, cx))
            })
            .expect("failed to open initial test window")
        });

        cx.update_window(window_handle, |_, window, app| window.draw(app).clear(app))
            .expect("draw initial test window");

        assert_eq!(cx.windows().len(), 1);

        cx.simulate_keystrokes(window_handle, "ctrl-b");
        assert_eq!(cx.windows().len(), 1);

        cx.simulate_keystrokes(window_handle, "c");
        assert_eq!(cx.windows().len(), 1);
        cx.read(|app| {
            assert_eq!(layout.read(app).workspace.active_window_title(), "Window 2");
        });
    }
}
