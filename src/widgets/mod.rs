mod category_bar;
mod emoji_grid;

pub use category_bar::{CategoryBar, Category};
pub use emoji_grid::{EmojiClick, EmojiGrid};

use crate::state::AppState;

/// Filter to only base emojis (no skin tone variants)
fn filter_base_emojis<'a>(emojis: impl Iterator<Item = &'a emojis::Emoji>) -> Vec<&'a emojis::Emoji> {
    emojis
        .filter(|e| e.skin_tone().is_none())
        .collect()
}

/// Search emojis by name or shortcode
pub fn search_emojis(query: &str) -> Vec<&'static emojis::Emoji> {
    if query.is_empty() {
        return Vec::new();
    }

    let query_lower = query.to_lowercase();
    emojis::iter()
        .filter(|e| e.skin_tone().is_none()) // Only base emojis
        .filter(|e| {
            e.name().to_lowercase().contains(&query_lower)
                || e.shortcode()
                    .map(|sc| sc.to_lowercase().contains(&query_lower))
                    .unwrap_or(false)
        })
        .take(100) // Limit results for performance
        .collect()
}

impl Category {
    pub fn emojis(&self, state: &AppState) -> Vec<&'static emojis::Emoji> {
        match self {
            Category::Recent => {
                state.recent_emojis()
                    .iter()
                    .filter_map(|s| emojis::get(s))
                    .collect()
            }
            Category::Smileys => filter_base_emojis(emojis::Group::SmileysAndEmotion.emojis()),
            Category::People => filter_base_emojis(emojis::Group::PeopleAndBody.emojis()),
            Category::Animals => filter_base_emojis(emojis::Group::AnimalsAndNature.emojis()),
            Category::Food => filter_base_emojis(emojis::Group::FoodAndDrink.emojis()),
            Category::Travel => filter_base_emojis(emojis::Group::TravelAndPlaces.emojis()),
            Category::Activities => filter_base_emojis(emojis::Group::Activities.emojis()),
            Category::Objects => filter_base_emojis(emojis::Group::Objects.emojis()),
            Category::Symbols => filter_base_emojis(emojis::Group::Symbols.emojis()),
            Category::Flags => filter_base_emojis(emojis::Group::Flags.emojis()),
            Category::Favorites => {
                state.favorites()
                    .iter()
                    .filter_map(|s| emojis::get(s))
                    .collect()
            }
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Category::Recent => "Recent",
            Category::Smileys => "Smileys & Emotion",
            Category::People => "People & Body",
            Category::Animals => "Animals & Nature",
            Category::Food => "Food & Drink",
            Category::Travel => "Travel & Places",
            Category::Activities => "Activities",
            Category::Objects => "Objects",
            Category::Symbols => "Symbols",
            Category::Flags => "Flags",
            Category::Favorites => "Favorites",
        }
    }
}
