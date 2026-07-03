use std::time::Duration;

use buoyant::{primitives::UnitPoint, view::prelude::*};

use crate::view::{
    color::{self},
    font,
};

pub struct ButtonStyle {
    pub height: u32,
    pub horizontal_padding: u32,
    pub vertical_padding: u32,
    pub background: color::Color,
    pub foreground: color::Color,
    pub background_pressed: color::Color,
    pub foreground_pressed: color::Color,

    pub animation_duration: Duration,

    pub font_size: u32,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            height: 24,
            horizontal_padding: 12,
            vertical_padding: 8,
            background: color::M3_SECONDARY_CONTAINER,
            foreground: color::M3_ON_SECONDARY_CONTAINER,
            background_pressed: color::M3_SECONDARY_CONTAINER,
            foreground_pressed: color::M3_ON_SECONDARY_CONTAINER,
            animation_duration: Duration::from_millis(200),
            font_size: font::SIZE_CAPTION,
        }
    }
}

impl ButtonStyle {
    pub fn large() -> Self {
        Self {
            height: 32,
            horizontal_padding: 16,
            vertical_padding: 12,
            font_size: font::SIZE_BODY,
            ..Self::default()
        }
    }

    pub fn filled_large() -> Self {
        Self {
            background: color::M3_PRIMARY,
            foreground: color::M3_ON_PRIMARY,
            background_pressed: color::M3_PRIMARY,
            foreground_pressed: color::M3_ON_PRIMARY,
            height: 32,
            horizontal_padding: 16,
            vertical_padding: 12,
            font_size: font::SIZE_BODY,
            ..Self::default()
        }
    }

    pub fn filled() -> Self {
        Self {
            background: color::M3_PRIMARY,
            foreground: color::M3_ON_PRIMARY,
            background_pressed: color::M3_PRIMARY,
            foreground_pressed: color::M3_ON_PRIMARY,
            ..Self::default()
        }
    }
}

pub fn button<'a, C: 'a, OnTapFn>(
    label: &'a str,
    style: ButtonStyle,
    on_tap: OnTapFn,
) -> impl View<color::Color, C> + 'a
where
    OnTapFn: Fn(&mut C) + 'a,
{
    Button::new(on_tap, move |button_state| {
        Text::new(label, &*font::MONTSERRAT)
            .with_font_size(style.font_size)
            .foreground_color(if button_state.is_pressed() {
                style.foreground_pressed
            } else {
                style.foreground
            })
            .hint_background_color(if button_state.is_pressed() {
                style.background_pressed
            } else {
                style.background
            })
            .padding(Edges::Horizontal, style.horizontal_padding)
            .padding(Edges::Vertical, style.vertical_padding)
            .flex_frame()
            .with_min_height(style.height)
            .background(
                Alignment::Center,
                Capsule
                    .foreground_color(if button_state.is_pressed() {
                        style.background_pressed
                    } else {
                        style.background
                    })
                    .scale_effect(
                        if button_state.is_pressed() { 0.9 } else { 1.0 },
                        UnitPoint::center(),
                    )
                    .animated(
                        Animation::ease_out(style.animation_duration),
                        button_state.is_pressed(),
                    ),
            )
            .animated(
                Animation::ease_out(style.animation_duration),
                button_state.is_pressed(),
            )
    })
    .geometry_group()
}
