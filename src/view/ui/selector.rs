use buoyant::{
    match_view,
    view::{prelude::*, scroll_view::ScrollDirection},
};
use embedded_graphics::prelude::RgbColor as _;

use crate::view::{color, font, spacing};

const CARD_HEIGHT: u32 = 56;

/// A generic selector view that displays a list of items and allows the user to select one
///
/// Items are displayed in a two-column layout, and on_select is called with the
/// item's associated ID (the second element of the tuple) when the user selects
/// an item.
pub fn selector<C, OnSelectFn>(
    title: &'static str,
    items: &'static [(String, usize)],
    on_select: OnSelectFn,
) -> impl View<color::Color, C> + use<C, OnSelectFn>
where
    OnSelectFn: Fn(&mut C, usize) + Copy,
{
    ScrollView::new(
        VStack::new((
            Text::new(title, &*font::MONTSERRAT).with_font_size(font::SIZE_HEADING),
            ForEach::<{ super::MAX_ITEMS }>::new_vertical(
                // It's a bit hacky, but it works.
                // To split the categories into two columns, we tell buoyant that
                // there are only half the number of categories, and then we index
                // into the original list to get the correct category names.
                &super::INDICES[0..(items.len().div_ceil(2))],
                move |i| {
                    let category_1 = &items[*i * 2];
                    // We're not guaranteed to have a second category if the number of categories is odd
                    let category_2 = items.get(*i * 2 + 1);

                    HStack::new((
                        crate::view::ui::card::card(
                            &category_1.0,
                            crate::view::ui::card::CardStyle::default(),
                            move |state: &mut C| {
                                on_select(state, category_1.1);
                            },
                        )
                        .flex_frame()
                        .with_ideal_height(CARD_HEIGHT),
                        match_view!(category_2, {
                            Some(category_2) => {
                                crate::view::ui::card::card(
                                    &category_2.0,
                                    crate::view::ui::card::CardStyle::default(),
                                    move |state: &mut C| {
                                        on_select(state, category_2.1);
                                    },
                                )
                                .flex_frame()
                                .with_ideal_height(CARD_HEIGHT)
                            },
                            None => {
                                EmptyView
                            },
                        }),
                    ))
                    .with_spacing(spacing::COMPONENT)
                },
            )
            .with_spacing(spacing::COMPONENT),
        ))
        .with_spacing(spacing::COMPONENT)
        .with_alignment(HorizontalAlignment::Center)
        .padding(Edges::All, spacing::SECTION_MARGIN)
        .foreground_color(color::Color::WHITE),
    )
    .with_direction(ScrollDirection::Vertical)
    .with_overlapping_bar(true)
    .with_bar_visibility(if items.len() > 4 {
        buoyant::view::scroll_view::ScrollBarVisibility::Always
    } else {
        buoyant::view::scroll_view::ScrollBarVisibility::Never
    })
}
