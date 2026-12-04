use std::path::PathBuf;

use gpui_kit::{
    component::{
        button::{Button, ButtonVariants},
        label::Label,
    },
    *,
};

actions!(mainLayout, [OpenProject]);

struct MainLayout {
    path: Option<PathBuf>,
    focus_handle: FocusHandle,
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
}

impl MainLayout {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        MainLayout {
            path: None,
            focus_handle,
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
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(Label::new(path))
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
