# doxa-selector-rs

[![Made with vexide badge](https://img.shields.io/badge/Made%20with-vexide-e6c85c.svg?logo=data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAMAAABEpIrGAAAAIGNIUk0AAHomAACAhAAA+gAAAIDoAAB1MAAA6mAAADqYAAAXcJy6UTwAAAHmUExURQAAAOXIW+bIXObIXNfb6dfb6djb6djb6eXIXOXIXObIXObIXObIXOXIXNjb6djb6djb6djb6eXIW+XIW+bIXObIW+bIW+bIW+bHW9jb6djb6djb6Njb6OXHXObIXObIXObHXObIW+XIW+XIW+bHXObHW9jb6Njb6dja6Nfb6uXHXOXHXObIXObIXObIXOXIW+bIW+bHXObHW+bIW9fb79jb6Njb6djb6djb6Njb6eXIXOXHXObIXObIXObHXObHW+bHXObIW+bIW9fb6djb6dja6Nfa6eXHXOXIW+bIW+bIW+bHW+bHXObHXObHXObIXObIXObIW+bHW+bIW+bHW+bHXObIW+bIXObIXOXHXOXHW+bHXOXIXOXHXOXHXObHXObHXObIW+XHW+bHXObIW+XHXObHXOXIXObIXObHW+bHW+XIXOXIXObIXObIW+bIW+bIXObIW+bIXObIW+bIW+bIXObIW+bIXOXIXObIXOXIW+bIW+bIW+bIW+bIXObHXOXHXOXHXObHXObIXObIXOXIW+XIW+XIXOXHXOXHXObHXObHXObHXObIXObIXObIXObIXObHXObIW+bIW+XHXObHXOXHXObIXObIXObIXObIXObIXObIW+bIXObHXObIXNjb6QAAAKYhk3UAAACfdFJOUwDh5EMBmudIQ+Fs7NM3PtzYMzbTAmLv0TRG4u1GNNHvAwNn8c4xUO5hAjDO8WcDBGvyyy4BWe3xZQMty/IEBHD0yCsDVloEKsj0cAQFdPXEKCjEdAUGePbBJSWYB333vSEhvcUlCIH5yL0jCYX6uiAKivjVth4Mjvv7jhmJ+rIbDZL8/JINC437rRwOl/2XDv66EJqaEBBui4p7Fa6uFUfmhQMAAAABYktHRACIBR1IAAAACXBIWXMAAA7DAAAOwwHHb6hkAAAAB3RJTUUH6QEaBTUsaXkSHwAAAURJREFUOMtjYBgZgHE+CDAxMzCwsC4AATZ2sDgHE1iCk4GLG8zg4WVg4OMHqxAQBMoLCYOFubkYRETFwExxCQYGSSmQAmkZBgZZObCgvKgCA4OikjKYo6LKwKDGtmCBuoYmg5Y2WEhHVw9km76BIZhrZMxgYmpmbmHJYGUNFrDhsoW4087eASzg6MTg7OLqxuDuAeZ6ennDfOLj6wcW8g8A8QKDwBy/4BCEX0PDwsGCEZEMDFERYOb8aB/k0IiJjQOLxickJkHk5yenoIRXalo6WDgjYz4MZGahqMjOyZ2PBvLyUVQUFMJVFBUXgemSUhQVZeUVEPnKquqaWjCrrh5FRUNjE0i0uaWVoa29A6yiswtFRXdP7/z5vX39YMXNIAUTJqLG/aTJvb1TpoKZ06bPmDlz5oxZaKlj9py58wY0eQ5aAACvpKcarQF0GAAAABl0RVh0U29mdHdhcmUAd3d3Lmlua3NjYXBlLm9yZ5vuPBoAAAAASUVORK5CYII=)](https://vexide.dev)
[![Contact us button](https://img.shields.io/badge/Contact%20us-c33e2e.svg)](https://github.com/orgs/doxa-robotics/discussions/new?category=general)

A simple autonomous selector written for the `vexide` platform. It has support
for categories and its usage is very similar to that of [`autons`](https://github.com/vexide/autons)' `SimpleSelect`.

> [!NOTE]
> The branding of the crate is currently set to our team's branding. Just fork
> the repo and change it if you would like.

## Screenshots

_The home page lists all unique categories (implementing the `Category` trait) and allows the user to select one._

![Home page listing categories](./images/home.png)

_After selecting a category, the user is presented with a list of routes (created with the `route!` macro) that belong to that category._

![Category page listing routes](./images/category.png)

_Clicking on a route shows a confirmation screen. If confirm is not pressed, the route is still run anyways, but the user is given a chance to cancel._

![Confirm route](./images/confirm.png)

_After route confirmation, a splash screen with the team branding is shown for the duration of the match._

![Confirmed route](./images/confirmed.png)

## Usage

```rust
use autons::prelude::*;
use doxa_selector::{route, DoxaSelect};
use vexide::prelude::*;

struct Robot {}

impl Robot {
    async fn route(&mut self) { }
}

// Use `SelectCompete` from `autons`

impl SelectCompete for Robot {}

// Implement the `DoxaSelectInterface` trait to provide interfacing

struct DoxaSelectInterfaceImpl { }

impl doxa_selector::DoxaSelectInterface for DoxaSelectInterfaceImpl {
    fn calibrating_enable(&self) -> bool {
        true
    }
    fn calibrating_calibrate(&mut self) {
        todo!("Perform any calibration steps here.");
    }
    fn calibrating_calibrating(&self) -> bool {
        false
    }
    fn diagnostics_enable(&self) -> bool {
        true
    }
    fn diagnostics_diagnostics(&self) -> Vec<(String, String)> {
        vec![
            (
                "Battery charge".to_string(),
                format!("{:.0}%", vexide::battery::capacity() * 100.0),
            ),
        ]
    }
}

// Run your program with `SelectCompete::compete`, passing a `DoxaSelect` instance with your routes and the interface implementation.

#[vexide::main]
async fn main(peripherals: Peripherals) {
    let robot = Robot {};

    robot
        .compete(DoxaSelect::new(
            peripherals.display,
            &[
                route!("Category name".to_string(), Robot::route),
            ],
            DoxaSelectInterfaceImpl {},
        ))
        .await;
}
```
