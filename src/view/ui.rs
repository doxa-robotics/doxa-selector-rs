use std::{cell::RefCell, rc::Rc, sync::OnceLock, time::Duration};

use buoyant::{
    transition::{Move, Slide},
    view::prelude::*,
};

use crate::{Route, view::image};

mod bottom_bar;
mod button;
mod calibrating_overlay;
mod card;
mod confirm_selection_screen;
mod diagnostics_screen;
mod select_category_screen;
mod select_route_screen;
mod selector;

/// Maximum number of items across all screens.
pub const MAX_ITEMS: usize = 12;
/// A slice of all possible item indices for use in hacky ForEach usages.
///
/// Used to avoid allocations.
static INDICES: [usize; MAX_ITEMS] = const {
    let mut arr = [0; MAX_ITEMS];
    let mut i = 0;
    while i < MAX_ITEMS {
        arr[i] = i;
        i += 1;
    }
    arr
};

static APP_DATA: OnceLock<DataCache> = OnceLock::new();

fn app_data() -> &'static DataCache {
    APP_DATA.get().expect("APP_DATA not initialized")
}

#[derive(Debug)]
struct DataCache {
    /// Names of all categories
    category_names: Vec<(String, usize)>,
    /// Routes for each category, indexed by category index.
    ///
    /// Tuple of (route name, global route index)
    category_routes: Vec<Vec<(String, usize)>>,
    routes: Vec<(&'static str, &'static str)>,
}

pub struct AppState {
    /// Current screen
    pub(super) screen: Screen,
    /// Interface to the crate user
    pub interface: Box<dyn crate::DoxaSelectInterface>,
    /// Whether the gyro is currently calibrating
    pub(super) gyro_calibrating: bool,
    /// Index of the currently selected route
    pub(super) selection: Rc<RefCell<Option<usize>>>,
    /// Cached diagnostics data
    diagnostics: Option<Vec<(String, String)>>,
}

impl AppState {
    /// Creates a new AppState with the given interface and categories.
    ///
    /// Caller must only call this once.
    pub fn new<C: crate::route::Category, R: 'static>(
        selection: Rc<RefCell<Option<usize>>>,
        interface: impl crate::DoxaSelectInterface + 'static,
        categories: &[C],
        routes: &[Route<C, R>],
    ) -> Self {
        let mut category_routes = vec![Vec::new(); categories.len()];
        for (i, route) in routes.iter().enumerate() {
            let category_index = categories
                .iter()
                .position(|c| *c == route.category)
                .unwrap_or_else(|| panic!("unexpected category"));
            category_routes[category_index].push((route.name.to_string(), i));
        }

        let routes = routes.iter().map(|r| (r.name, r.description)).collect();

        APP_DATA
            .set(DataCache {
                category_names: categories.iter().map(|s| s.to_string()).zip(0..).collect(),
                category_routes,
                routes,
            })
            .expect("failed to initialize app. did you do something unsafe with Display?");

        Self {
            screen: Screen::default(),
            diagnostics: None,
            gyro_calibrating: interface.calibrating_enable() && interface.calibrating_calibrating(),
            interface: Box::new(interface),
            selection,
        }
    }

    fn refresh_diagnostics(&mut self) {
        let interface = &*self.interface;
        if interface.diagnostics_enable() {
            self.diagnostics = Some(interface.diagnostics_diagnostics());
        } else {
            self.diagnostics = None;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) enum Screen {
    #[default]
    SelectCategory,
    SelectRoute(usize),
    ConfirmSelection,
    Confirmed,
    Diagnostics(Box<Screen>),
}

pub(super) fn root_view(
    state: &AppState,
) -> impl View<crate::view::color::Color, AppState> + use<> {
    ZStack::new((
        image::LOGO_CROPPED.as_ref().map(|img| {
            Image::new(img)
                .flex_frame()
                .with_alignment(Alignment::BottomTrailing)
                .with_infinite_max_height()
                .with_infinite_max_width()
        }),
        if matches!(state.screen.clone(), Screen::Confirmed) {
            image::SELECTED_BACKGROUND
                .as_ref()
                .map(|img| Image::new(img).flex_frame())
        } else {
            None
        }
        .transition(Slide::top()),
        VStack::new((
            // In principle, it would be better to use a match_view! here, but
            // because buoyant's implementation of OneOfN doesn't implement
            // animations correctly, we just stack everything and use
            // conditional rendering.
            ZStack::new((
                matches!(state.screen.clone(), Screen::SelectCategory).then(|| {
                    select_category_screen::select_category_screen(&app_data().category_names)
                        .transition(Slide::trailing())
                }),
                match state.screen {
                    Screen::SelectRoute(category_index) => Some(
                        select_route_screen::select_route_screen(
                            &app_data().category_routes[category_index],
                        )
                        .transition(Slide::trailing()),
                    ),
                    _ => None,
                },
                matches!(state.screen.clone(), Screen::ConfirmSelection).then(|| {
                    let selection = *state.selection.borrow();
                    let (route_name, route_description) = selection
                        .and_then(|i| app_data().routes.get(i))
                        .expect("missing selection for ConfirmSelection");

                    confirm_selection_screen::confirm_selection_screen(
                        route_name,
                        route_description,
                    )
                    .transition(Slide::trailing())
                }),
                matches!(state.screen.clone(), Screen::Confirmed).then(|| {
                    EmptyView
                        .flex_frame()
                        .with_infinite_max_height()
                        .with_infinite_max_width()
                }),
                matches!(state.screen.clone(), Screen::Diagnostics(_)).then(|| {
                    diagnostics_screen::diagnostics_screen(state).transition(Move::bottom())
                }),
            )),
            bottom_bar::bottom_bar(state),
        )),
        calibrating_overlay::calibrating_overlay(state.gyro_calibrating),
    ))
    .animated(
        Animation::ease_in_out(Duration::from_millis(400)),
        match state.screen.clone() {
            Screen::SelectCategory => 0,
            Screen::SelectRoute(_) => 1,
            Screen::ConfirmSelection => 2,
            Screen::Confirmed => 3,
            Screen::Diagnostics(_) => 4,
        },
    )
}
