//! The glass read as a health check (item walleye-proven-7-glass-health): while the display is lit, the encoder's
//! vsync rate, the DSI and underrun error counts and the panel's own power mode, each `pass`, `fail` or `skip`.
//!
//! [`drm`], [`counts`] and [`power_mode`] read what the kernel prints; the attended glass read
//! (procedures/steps, run 52 and 53) reads it through the same three. [`phone`] takes the reading off the
//! phone's files; [`health`] judges it and says nothing it has not counted.

pub mod counts;
pub mod drm;
pub mod health;
pub mod phone;
pub mod power_mode;
