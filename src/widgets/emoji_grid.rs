use gtk4::prelude::*;
use gtk4::{Button, FlowBox, ScrolledWindow};

/// Click info passed to handler
pub struct EmojiClick {
    pub emoji: String,
    pub right_click: bool,
    pub shift_held: bool,
}

#[derive(Clone)]
pub struct EmojiGrid {
    pub scroll: ScrolledWindow,
    pub flowbox: FlowBox,
}

impl EmojiGrid {
    pub fn new() -> Self {
        let flowbox = FlowBox::builder()
            .selection_mode(gtk4::SelectionMode::None)
            .homogeneous(true)
            .column_spacing(4)
            .row_spacing(4)
            .min_children_per_line(8)
            .max_children_per_line(10)
            .margin_start(8)
            .margin_end(8)
            .margin_bottom(8)
            .valign(gtk4::Align::Start) // Don't expand vertically
            .build();

        let scroll = ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .vscrollbar_policy(gtk4::PolicyType::Automatic)
            .vexpand(true)
            .child(&flowbox)
            .build();

        Self { scroll, flowbox }
    }

    pub fn populate<F>(&self, emojis: &[&emojis::Emoji], on_click: F)
    where
        F: Fn(EmojiClick) + Clone + 'static,
    {
        // Clear existing
        while let Some(child) = self.flowbox.first_child() {
            self.flowbox.remove(&child);
        }

        for emoji in emojis {
            let btn = Button::builder()
                .label(emoji.as_str())
                .tooltip_text(emoji.name())
                .width_request(36)
                .height_request(36)
                .valign(gtk4::Align::Center)
                .halign(gtk4::Align::Center)
                .build();
            btn.add_css_class("flat");
            btn.add_css_class("emoji-button");

            // Left-click handler using Button's native clicked signal
            let emoji_str = emoji.as_str().to_string();
            let cb = on_click.clone();
            btn.connect_clicked(move |_| {
                // Get modifier state from display's seat
                let shift_held = if let Some(display) = gtk4::gdk::Display::default() {
                    if let Some(seat) = display.default_seat() {
                        if let Some(keyboard) = seat.keyboard() {
                            keyboard
                                .modifier_state()
                                .contains(gtk4::gdk::ModifierType::SHIFT_MASK)
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    false
                };

                cb(EmojiClick {
                    emoji: emoji_str.clone(),
                    right_click: false,
                    shift_held,
                });
            });

            // Right-click handler
            let right_gesture = gtk4::GestureClick::new();
            right_gesture.set_button(3);
            let emoji_str = emoji.as_str().to_string();
            let cb = on_click.clone();
            right_gesture.connect_released(move |gesture, _, _, _| {
                let shift_held = gesture
                    .current_event_state()
                    .contains(gtk4::gdk::ModifierType::SHIFT_MASK);
                cb(EmojiClick {
                    emoji: emoji_str.clone(),
                    right_click: true,
                    shift_held,
                });
            });
            btn.add_controller(right_gesture);

            self.flowbox.append(&btn);
        }
    }
}
