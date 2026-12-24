//! # led-layout — where pixels live in space
//!
//! Owns the logical pixel model ([`PixelLogical`]/[`Layout`]), the prop generators
//! ([`LayoutBuilder`]), and the [`LayoutMapper`] that compiles a layout into a
//! [`led_core::CompiledLayout`] for the HAL. Pure logical space; the one mapping is applied
//! once, downstream, at the HAL.

#![forbid(unsafe_code)] // TD-040 adenda 6 rev. 3 (P-c3, requisito B): nenhum `unsafe` nesta raiz de produção
pub mod mapper;
pub mod model;
pub mod props;
pub mod rig;

pub use mapper::LayoutMapper;
pub use model::{GroupId, Layout, PixelLogical};
pub use props::LayoutBuilder;
pub use rig::{build_rig, PlacedStrip, RigPlan, RigTemplate, StripTemplate};
