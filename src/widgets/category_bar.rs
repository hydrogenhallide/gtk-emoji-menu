use gtk4::prelude::*;
use gtk4::ToggleButton;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Recent,
    Smileys,
    People,
    Animals,
    Food,
    Travel,
    Activities,
    Objects,
    Symbols,
    Flags,
    Favorites,
}

impl Category {
    fn all() -> &'static [(Category, &'static str, &'static str)] {
        &[
            (Category::Recent, "document-open-recent-symbolic", "Recent"),
            (Category::Smileys, "emoji-people-symbolic", "Smileys & Emotion"),
            (Category::People, "system-users-symbolic", "People & Body"),
            (Category::Animals, "emoji-nature-symbolic", "Animals & Nature"),
            (Category::Food, "emoji-food-symbolic", "Food & Drink"),
            (Category::Travel, "airplane-mode-symbolic", "Travel & Places"),
            (Category::Activities, "emoji-activities-symbolic", "Activities"),
            (Category::Objects, "emoji-objects-symbolic", "Objects"),
            (Category::Symbols, "emoji-symbols-symbolic", "Symbols"),
            (Category::Flags, "emoji-flags-symbolic", "Flags"),
            (Category::Favorites, "starred-symbolic", "Favorites"),
        ]
    }
}

pub struct CategoryBar {
    pub container: gtk4::Box,
    buttons: Vec<ToggleButton>,
    callback: Rc<RefCell<Option<Box<dyn Fn(Category)>>>>,
}

impl CategoryBar {
    pub fn new() -> Self {
        let container = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Horizontal)
            .spacing(2)
            .margin_start(8)
            .margin_end(8)
            .margin_top(8)
            .halign(gtk4::Align::Center)
            .build();

        let callback: Rc<RefCell<Option<Box<dyn Fn(Category)>>>> = Rc::new(RefCell::new(None));
        let mut buttons = Vec::new();

        for (_, (category, icon, tooltip)) in Category::all().iter().enumerate() {
            let btn = ToggleButton::builder()
                .icon_name(*icon)
                .tooltip_text(*tooltip)
                .build();
            btn.add_css_class("flat");
            btn.add_css_class("category-button");

            // Start with Smileys selected
            if *category == Category::Smileys {
                btn.set_active(true);
            }

            let callback = Rc::clone(&callback);
            let category = *category;

            btn.connect_toggled(move |btn| {
                if btn.is_active() {
                    // Deactivate other buttons (radio behavior)
                    // We'll set this up after all buttons are created
                    if let Some(ref cb) = *callback.borrow() {
                        cb(category);
                    }
                }
            });

            container.append(&btn);
            buttons.push(btn);
        }

        // Set up radio behavior
        for (i, btn) in buttons.iter().enumerate() {
            let buttons_clone = buttons.clone();
            let idx = i;
            btn.connect_toggled(move |btn| {
                if btn.is_active() {
                    for (j, other) in buttons_clone.iter().enumerate() {
                        if j != idx {
                            other.set_active(false);
                        }
                    }
                }
            });
        }

        Self {
            container,
            buttons,
            callback,
        }
    }

    pub fn connect_category_changed<F: Fn(Category) + 'static>(&self, f: F) {
        *self.callback.borrow_mut() = Some(Box::new(f));
    }
}

impl Clone for CategoryBar {
    fn clone(&self) -> Self {
        Self {
            container: self.container.clone(),
            buttons: self.buttons.clone(),
            callback: Rc::clone(&self.callback),
        }
    }
}
