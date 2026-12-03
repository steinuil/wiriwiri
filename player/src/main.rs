use adw::prelude::AdwApplicationWindowExt;
use gio::ApplicationFlags;
use gtk::prelude::{BoxExt, GtkWindowExt as _};
use relm4_macros::view;

pub(crate) const APP: &str = "wiriwiri";
const APPLICATION_NAME: &str = "Wiri Wiri";
const APPLICATION_ID: &str = "work.neets.wiriwiri";

fn main() {
    let app = adw::Application::new(Some(APPLICATION_ID), ApplicationFlags::default());
}

fn main_window(app: &adw::Application) {
    view! {
        adw::ApplicationWindow {
            set_title: Some(APPLICATION_NAME),

            #[wrap(Some)]
            set_content = &gtk::Box {
                append = &gtk::GLArea::new(),
            }
        }
    }
}
