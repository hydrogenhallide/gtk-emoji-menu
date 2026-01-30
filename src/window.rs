use gtk4::prelude::*;
use gtk4::glib;
use libadwaita as adw;
use libadwaita::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use crate::actions;
use crate::state::AppState;
use crate::widgets::{CategoryBar, Category, EmojiClick, EmojiGrid};

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Emoji Picker")
        .default_width(380)
        .default_height(420)
        .resizable(false)
        .build();

    // Force dark theme
    let style_manager = adw::StyleManager::default();
    style_manager.set_color_scheme(adw::ColorScheme::ForceDark);

    // Initialize state
    let state = Rc::new(RefCell::new(AppState::new()));

    // Main layout
    let main_box = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(0)
        .build();

    // Category bar
    let category_bar = CategoryBar::new();
    main_box.append(&category_bar.container);

    // Search entry
    let search_entry = gtk4::SearchEntry::builder()
        .placeholder_text("Search emojis")
        .margin_start(8)
        .margin_end(8)
        .margin_top(8)
        .build();
    search_entry.add_css_class("search-entry");
    main_box.append(&search_entry);

    // Category label
    let category_label = gtk4::Label::builder()
        .label("Smileys & Emotion")
        .halign(gtk4::Align::Start)
        .build();
    category_label.add_css_class("category-label");
    main_box.append(&category_label);

    // Emoji grid
    let emoji_grid = EmojiGrid::new();
    main_box.append(&emoji_grid.scroll);

    // Initial population
    let current_category = Rc::new(RefCell::new(Category::Smileys));
    populate_grid(&emoji_grid, &state, &window, *current_category.borrow());

    // Category bar click handlers
    {
        let emoji_grid = emoji_grid.clone();
        let state = Rc::clone(&state);
        let window = window.clone();
        let current_category = Rc::clone(&current_category);
        let category_label = category_label.clone();

        category_bar.connect_category_changed(move |category| {
            *current_category.borrow_mut() = category;
            category_label.set_label(category.label());
            populate_grid(&emoji_grid, &state, &window, category);
        });
    }

    // Search handler
    {
        let emoji_grid = emoji_grid.clone();
        let state = Rc::clone(&state);
        let window = window.clone();
        let current_category = Rc::clone(&current_category);
        let category_label = category_label.clone();

        search_entry.connect_search_changed(move |entry| {
            let query = entry.text().to_string();
            if query.is_empty() {
                let cat = *current_category.borrow();
                category_label.set_label(cat.label());
                populate_grid(&emoji_grid, &state, &window, cat);
            } else {
                category_label.set_label("Search Results");
                populate_grid_search(&emoji_grid, &state, &window, &query);
            }
        });
    }

    // Escape key to close
    let key_controller = gtk4::EventControllerKey::new();
    {
        let window = window.clone();
        key_controller.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                window.close();
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
    }
    window.add_controller(key_controller);

    window.set_content(Some(&main_box));

    // Focus search on open
    search_entry.grab_focus();

    window
}

fn populate_grid(
    grid: &EmojiGrid,
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    category: Category,
) {
    let emojis = category.emojis(&state.borrow());
    let state = Rc::clone(state);
    let window = window.clone();

    grid.populate(&emojis, move |click| {
        handle_emoji_click(click, &state, &window);
    });
}

fn populate_grid_search(
    grid: &EmojiGrid,
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
    query: &str,
) {
    let emojis = crate::widgets::search_emojis(query);
    let state = Rc::clone(state);
    let window = window.clone();

    grid.populate(&emojis, move |click| {
        handle_emoji_click(click, &state, &window);
    });
}

fn handle_emoji_click(
    click: EmojiClick,
    state: &Rc<RefCell<AppState>>,
    window: &adw::ApplicationWindow,
) {
    // Add to recent
    state.borrow_mut().add_recent(&click.emoji);

    if click.right_click {
        // Copy to clipboard (window stays open)
        actions::copy_to_clipboard(&click.emoji, window);
    } else if click.shift_held {
        // Shift+click: type emoji but keep window open
        actions::type_emoji_keep_open(&click.emoji, window);
    } else {
        // Normal click: type emoji and close
        actions::type_emoji(&click.emoji, window);
    }
}
