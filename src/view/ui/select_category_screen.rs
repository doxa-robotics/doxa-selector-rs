use buoyant::view::View;

use crate::view::{color, AppState};

pub fn select_category_screen(
    category_names: &'static [(String, usize)],
) -> impl View<color::Color, AppState> + use<> {
    super::selector::selector(
        "Select category",
        category_names,
        move |state: &mut AppState, category_index: usize| {
            state.screen = crate::view::ui::Screen::SelectRoute(category_index);
        },
    )
}
