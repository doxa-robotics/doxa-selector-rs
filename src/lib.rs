//! `autons`-compatible touchscreen-based autonomous route selector with
//! animations and Material 3 design.
#![feature(trait_alias)]
#![feature(never_type)]

use std::{cell::RefCell, rc::Rc};

use autons::Selector;
use vexide::{
    display::Display,
    task::{self, Task},
};

mod driver;
mod route;
mod view;

pub use route::*;

pub trait DoxaSelectInterface {
    /// Whether the calibration feature is enabled.
    ///
    /// If true, a "Calibrate" button will be shown in the UI. You must implement
    /// the calibration logic in `calibrating_calibrate` and `calibrating_calibrating`
    /// if this returns true.
    fn calibrating_enable(&self) -> bool {
        false
    }
    /// Starts the calibration process.
    fn calibrating_calibrate(&mut self) {
        panic!("when calibrating ui is enabled, you must implement calibrating_calibrate");
    }
    /// Returns a bool that indicates whether calibration is in progress.
    fn calibrating_calibrating(&self) -> bool {
        panic!(
            "when calibrating ui is enabled, you must implement calibrating_calibrating to return the calibration state"
        );
    }

    /// Whether the diagnostics screen is enabled.
    ///
    /// If true, a "Diagnostics" button will be shown in the UI. You must implement
    /// the diagnostics_diagnostics method if this returns true.
    fn diagnostics_enable(&self) -> bool {
        false
    }
    /// Returns a list of key-value pairs representing diagnostics data.
    ///
    /// There is a maximum of 16 entries.
    fn diagnostics_diagnostics(&self) -> Vec<(String, String)> {
        panic!(
            "when diagnostics ui is enabled, you must implement diagnostics_diagnostics to return diagnostics"
        );
    }
    /// Whether the diagnostics screen should use a compact layout.
    fn diagnostics_compact(&self) -> bool {
        false
    }
}

/// Touchscreen-based autonomous route selector with animations and Material 3
/// design.
///
/// This struct implements the [`Selector`] trait and can be used with the `autons`
/// [`SelectCompete`] trait if using vexide's competition runtime.
///
/// [`SelectCompete`]: autons::compete::SelectCompete
pub struct DoxaSelect<C: Category, R: 'static> {
    selection: Rc<RefCell<Option<usize>>>,
    routes: Vec<Route<C, R>>,
    _task: Task<()>,
}

impl<C: Category, R> DoxaSelect<C, R> {
    /// Creates a new selector from a [`Display`] peripheral and array of routes.
    pub fn new(
        display: Display,
        routes: &[Route<C, R>],
        interface: impl DoxaSelectInterface + 'static,
    ) -> Self {
        assert!(
            !routes.is_empty(),
            "DoxaSelect requires at least one route."
        );
        assert!(
            routes.len() <= view::MAX_ITEMS,
            "DoxaSelect has a maximum route limit of {} routes",
            view::MAX_ITEMS
        );

        let categories = {
            let mut cats = routes
                .iter()
                .map(|route| route.category)
                .collect::<Vec<_>>();
            cats.sort_unstable();
            cats.dedup();
            cats
        };

        let selection = Rc::new(RefCell::new(None));
        let state = view::AppState::new(selection.clone(), interface, &categories, routes);

        Self {
            selection,
            routes: routes.to_vec(),
            _task: task::spawn(async move {
                view::run(display, state).await;
            }),
        }
    }

    /// Programmatically selects an autonomous route by index.
    pub fn select(&mut self, index: usize) {
        self.selection.replace(Some(index));
    }
}

impl<C: Category, R> Selector<R> for DoxaSelect<C, R> {
    async fn run(&self, robot: &mut R) {
        let selection = *self.selection.borrow();
        if let Some(index) = selection {
            log::info!(
                "Selected route: {} (index: {})",
                self.routes[index].name,
                index
            );
            (self.routes[index].callback)(robot).await;
        } else {
            log::warn!("No route selected.")
        }
    }
}
