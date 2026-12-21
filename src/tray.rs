#[cfg(any(target_os = "windows", target_os = "macos"))]
mod imp {
    use crate::native;
    use crossbeam_channel::{unbounded, Receiver, Sender};
    use eframe::egui::Context;
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };

    pub enum TrayMsg {
        Show,
        Quit,
    }

    pub struct Tray {
        _icon: TrayIcon,
        rx: Receiver<TrayMsg>,
    }

    impl Tray {
        pub fn poll(&self) -> Vec<TrayMsg> {
            self.rx.try_iter().collect()
        }
    }

    fn show(tx: &Sender<TrayMsg>, ctx: &Context) {
        native::show_window();
        let _ = tx.send(TrayMsg::Show);
        ctx.request_repaint();
    }

    fn quit(tx: &Sender<TrayMsg>, ctx: &Context) {
        if native::should_exit_directly() {
            std::process::exit(0);
        }
        let _ = tx.send(TrayMsg::Quit);
        ctx.request_repaint();
    }

    pub fn create(ctx: &Context, rgba: Vec<u8>, size: u32) -> Option<Tray> {
        let icon = Icon::from_rgba(rgba, size, size).ok()?;
        let menu = Menu::new();
        let show_item = MenuItem::new("Show SearchAnything", true, None);
        let quit_item = MenuItem::new("Quit", true, None);
        menu.append(&show_item).ok()?;
        menu.append(&PredefinedMenuItem::separator()).ok()?;
        menu.append(&quit_item).ok()?;

        let (tx, rx) = unbounded();
        {
            let (tx, ctx) = (tx.clone(), ctx.clone());
            TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| match e {
                TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } | TrayIconEvent::DoubleClick { .. } => {
                    show(&tx, &ctx)
                }
                _ => {}
            }));
        }
        {
            let (show_id, quit_id, ctx) = (show_item.id().clone(), quit_item.id().clone(), ctx.clone());
            MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                if e.id == show_id {
                    show(&tx, &ctx);
                } else if e.id == quit_id {
                    quit(&tx, &ctx);
                }
            }));
        }
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("SearchAnything  -  by cybersecpwner")
            .with_icon(icon)
            .build()
            .ok()?;
        Some(Tray { _icon: icon, rx })
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
pub use imp::*;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod stub {
    use eframe::egui::Context;
    pub enum TrayMsg {
        Show,
        Quit,
    }
    pub struct Tray;
    impl Tray {
        pub fn poll(&self) -> Vec<TrayMsg> {
            Vec::new()
        }
    }
    pub fn create(_: &Context, _: Vec<u8>, _: u32) -> Option<Tray> {
        None
    }
}
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub use stub::*;
