//! UI layer: `pages` host `eframe::App` · `layouts` compose · `partials` render with `components`.

// Reusable UI library: some components are reserved for future pages.
#[allow(dead_code, unused_imports)]
pub mod components;
pub mod layouts;
pub mod pages;
pub mod partials;
