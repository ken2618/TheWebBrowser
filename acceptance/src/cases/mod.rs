use crate::{
    driver::{Browser, pause, until},
    site::Site,
};
use serde_json::json;
use std::time::Instant;
type Check = Result<(), String>;

macro_rules! require {
    ($condition:expr,$($details:tt)+) => {
        let matched:bool=$condition; if !matched {return Err(format!($($details)+));}
    }
}

mod cache;
mod foundation;
mod stability;
mod visuals;

pub struct Case {
    pub phase: u8,
    pub name: &'static str,
    pub pending: bool,
    pub check: fn(&mut Browser, &Site) -> Check,
}

macro_rules! case {
    ($phase:literal,$module:ident::$name:ident,$pending:literal) => {
        Case {
            phase: $phase,
            name: stringify!($name),
            pending: $pending,
            check: $module::$name,
        }
    };
}

pub const CASES: &[Case] = &[
    case!(1, foundation::redirect_history, false),
    case!(1, foundation::cancel_and_recover, false),
    case!(1, foundation::background_completion, false),
    case!(1, foundation::connection_interruption, false),
    case!(1, foundation::invalid_address, false),
    case!(2, visuals::dark_background, true),
    case!(2, visuals::readable_ink, true),
    case!(2, visuals::late_surface, true),
    case!(2, visuals::embedded_frame, true),
    case!(2, visuals::no_white_flash, true),
    case!(2, visuals::preserve_media, false),
    case!(2, visuals::preserve_dark_panel, false),
    case!(3, visuals::block_network_ad, true),
    case!(3, visuals::collapse_ad_space, true),
    case!(3, visuals::remove_reinserted_ad, true),
    case!(3, visuals::preserve_editorial_content, false),
    case!(4, cache::offline_render, true),
    case!(4, cache::offline_restart, true),
    case!(4, cache::query_isolation, true),
    case!(4, cache::warm_reopen, true),
    case!(4, cache::no_store_privacy, false),
    case!(4, cache::expired_refresh, false),
    case!(5, stability::hover_lock, true),
    case!(5, stability::insertion_lock, true),
    case!(5, stability::font_swap_lock, true),
    case!(5, stability::press_lock, true),
    case!(5, stability::prevent_misdirection, true),
    case!(5, stability::prevent_overlay_click, true),
    case!(5, stability::normal_input, false),
    case!(6, stability::stable_turns_green, true),
    case!(6, stability::no_premature_green, true),
    case!(6, stability::revoke_and_recover, true),
    case!(6, stability::clear_on_failure, true),
    case!(6, stability::per_tab_indicator, true),
    case!(7, foundation::renderer_recovery, false),
    case!(7, foundation::tab_resources, false),
    case!(7, foundation::local_latency, false),
    case!(7, foundation::profile_isolation, false),
    case!(8, foundation::wrapper_lifecycle, false),
    case!(8, foundation::page_interaction, false),
];

#[test]
fn inventory_is_unique_and_complete() {
    let mut names = std::collections::HashSet::new();
    for case in CASES {
        assert!(names.insert(case.name));
    }
    for phase in 1..=8 {
        assert!(CASES.iter().any(|c| c.phase == phase));
    }
}
