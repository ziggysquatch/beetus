//! # Beetus
//!
//! An application to convert readings from the mytouch AccuCheck Guide blood sugar 
//! readings as a CSV file and make a spreadsheet showing fasting readings for 
//! before breakfast, lunch, and dinner.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example

use eframe::egui;
use beetus::graphical::{MyApp};

fn main() -> eframe::Result {//Result<(), XlsxError> {
//    let data_map: BTreeMap<Reverse<NaiveDate>, Vec<TheSugars>> = readings().unwrap();
//    spreadsheet(data_map)?;
//    Ok(())
    env_logger::init(); // Log to stderr (if you run with `RUST_LOG=debug`).
    // Load icon data (ensure image crate is in Cargo.toml)
    let icon_data = eframe::icon_data::from_png_bytes(include_bytes!("../diabetes.png"))
        .expect("Failed to load icon");
    let options = eframe::NativeOptions {
        centered: true,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([780.0, 340.0]) // wide enough for the drag-drop overlay text
            .with_icon(icon_data)
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Beetus",
        options,
        Box::new(|_cc| Ok(Box::<MyApp>::default())),
    )

}