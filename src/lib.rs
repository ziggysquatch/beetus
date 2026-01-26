
pub mod graphical {
    use eframe::egui::{self, FontFamily, FontId};
    use std::path::{PathBuf};
    use crate::beetuslib::{spreadsheet};
    use egui::{Align2, Color32, Id, LayerId, Order, TextStyle};
    use std::fmt::Write as _;
//    use nfd2::Response;
    use rfd::FileDialog;
    use chrono::{Local};


    #[derive(Default)]
    pub struct MyApp {
        dropped_files: Vec<egui::DroppedFile>,
        picked_path: Option<String>,
        input_days: String,
        pub error_message: String,
    }

    impl eframe::App for MyApp {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            egui::CentralPanel::default()
                .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(35, 35)))
                .show(ctx, |ui| {

                    ui.horizontal(|ui| {
                        ui.add_sized([350.0,40.0],egui::Label::new(egui::RichText::new("Drag-and-drop MySugar CSV file or select a file: ")
                            .size(16.0)
                            .color(egui::Color32::WHITE)));

                        if ui.add_sized([120.0,40.0],egui::Button::new(egui::RichText::new("Open CSV file")
                            .color(egui::Color32::WHITE)))
                            .clicked() {
                            if let Some(path) = rfd::FileDialog::new().pick_file() {
                                self.picked_path = Some(path.display().to_string());
                            }
                        }
                    });


                    if let Some(picked_path) = &self.picked_path {
                        ui.horizontal(|ui| {
                            ui.label("Picked file:");
                            ui.monospace(picked_path);
                        });
                    }

                    // Show dropped files (if any):
                    if !self.dropped_files.is_empty() {
                        ui.group(|ui| {
                            ui.label("Dropped file:");

                            if let Some(file) = self.dropped_files.first().cloned() {
                                let mut info = if let Some(path) = &file.path {
                                    path.display().to_string()
                                } else if !file.name.is_empty() {
                                    file.name.clone()
                                } else {
                                    "???".to_owned()
                                };

                                let mut additional_info = vec![];
                                if !file.mime.is_empty() {
                                    additional_info.push(format!("type: {}", file.mime));
                                }
                                if let Some(bytes) = &file.bytes {
                                    additional_info.push(format!("{} bytes", bytes.len()));
                                }
                                if !additional_info.is_empty() {
                                    info += &format!(" ({})", additional_info.join(", "));
                                }

                                ui.label(info);
                            }
                        });
                    }

                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        // Add the label
                        ui.add_sized([190.0,40.0],egui::Label::new(egui::RichText::new("Days past to include in report: ")
                            .color(egui::Color32::WHITE)));

                        // Add the text edit box, bound to self.input_text
                        ui.add(
                            egui::TextEdit::singleline(&mut self.input_days)
                                .desired_width(20.0)
                                .min_size(egui::vec2(40.0,30.0))
                                .font(FontId {size: 16.0, family: FontFamily::Proportional})
                                .vertical_align(egui::Align::Center)
                        );

                    });                

                    // Generate the spreadsheet
                    let enabled_state = !self.dropped_files.is_empty() || !self.picked_path.is_none();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::BOTTOM), |ui| {
                        ui.add_enabled_ui(enabled_state, |ui| { 
                            if ui.add_sized([220.0,40.0],egui::Button::new(egui::RichText::new("Generate Sugars Report")
                            .color(egui::Color32::WHITE)))
                            .clicked() {
                                if !self.dropped_files.is_empty() {
                                    if let Some(file) = self.dropped_files.first().cloned() {
                                        let thepath = file.path.unwrap();
                                        let file_string = &thepath.display().to_string();
                                        let savefile = pick_save_file_blocking();
                                        if let Err(e) = spreadsheet(file_string, &self.input_days, savefile) {
                                            self.error_message = e.to_string();
                                            error_thing(ctx.clone(), &self.error_message);
                                        }
                                    } else if let Some(picked_path) = &self.picked_path {
                                        let savefile = pick_save_file_blocking();
                                        if let Err(e) = spreadsheet(picked_path, &self.input_days, savefile) {
                                            self.error_message = e.to_string();
                                            error_thing(ctx.clone(), &self.error_message);
                                        }
                                    }
                                }
                            }

                        })

                    });

            preview_files_being_dropped(ctx);

            // Collect dropped files:
            ctx.input(|i| {
                if !i.raw.dropped_files.is_empty() {
                    self.dropped_files = i.raw.dropped_files.clone();
                }
            });

            });
        }
    }

    fn error_thing(ctx: egui::Context, e: &String) {
        if !e.is_empty() {
            egui::Window::new("Error")
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(&ctx, |ui| {
                ui.label(format!("An error occurred: {}", e));
                if ui.button("OK").clicked() {
                    ui.close();
                }
            });
        }  
    }


    /// Preview hovering files:
    fn preview_files_being_dropped(ctx: &egui::Context) {
        if !ctx.input(|i| i.raw.hovered_files.is_empty()) {
            let text= ctx.input(|i| {
                let mut text = "Dropping file:\n".to_owned();
                if let Some(file) = i.raw.hovered_files.first().cloned() { 
                    if let Some(path) = &file.path {
                        write!(text, "\n{}", path.display()).ok();
                    } else if !file.mime.is_empty() {
                        write!(text, "\n{}", file.mime).ok();
                    } else {
                        text += "\n???";
                    }
                }
                text
            });
            
            let painter =
                ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("file_drop_target")));

            let content_rect = ctx.content_rect();
            painter.rect_filled(content_rect, 0.0, Color32::from_black_alpha(192));
            painter.text(
                content_rect.center(),
                Align2::CENTER_CENTER,
                text,
                TextStyle::Heading.resolve(&ctx.style()),
                Color32::WHITE,
            );
        }
    }

    fn pick_save_file_blocking() -> PathBuf {
        let mut file_path = PathBuf::new();
        let namedate = Local::now().date_naive();
        let savename = format!("beetus-{namedate}.xlsx");
        let file_path_opt = FileDialog::new()
            .add_filter("Excel", &["xlsx"]) // Optional: Add filters
//            .set_directory("/")                 // Optional: Set a starting directory
            .set_file_name(savename)      // Optional: Suggest a default file name
            .save_file();
        match file_path_opt {
            Some(path) => {
                println!("saved");
                file_path = path;
            },
            None => println!("cancelled save"),
        };
        file_path
    }

}


pub mod beetuslib {
    use std::{cmp::Reverse, path::PathBuf};
    use chrono::{NaiveDate, NaiveTime, Duration, Local, Timelike};
    use std::{collections::BTreeMap, error::Error};
    use rust_xlsxwriter::{Format, FormatUnderline, Workbook, Worksheet, XlsxError};

    struct Datetime {
        date: String,
        time: String,
    }

    impl Datetime {
        fn temporaldate(&self) -> NaiveDate {
            let naive_date = NaiveDate::parse_from_str(&self.date, "%b%e, %Y").unwrap();
            naive_date
        }
        fn temporaltime(&self) -> NaiveTime {
            let naive_time = NaiveTime::parse_from_str(&self.time, "%l:%M:%S %p").unwrap();
            naive_time
        }
    }

    pub fn days_ago(days: i64) -> NaiveDate {
        let today = Local::now().date_naive(); // Or Utc::now().date_naive();
        let many_days_ago = today - Duration::days(days);
        many_days_ago
    }

    fn colors(&val: &i32) -> Format {
        let orange = Format::new().set_background_color("#F0AC00");
        let green = Format::new().set_background_color("#8EB927");
        let red = Format::new().set_background_color("#E75D32");
        let trans = Format::new().set_background_color("#00000000");
        match val {
            n if n < 90 => orange,
            n if n < 160 => green,
            n if n <= 180 => orange,
            n if n > 180 => red,
            _ => trans,
        }
    }

    pub fn spreadsheet(filepath: &String, days: &String, savename: PathBuf) -> Result<(), XlsxError> {
        let mut workbook = Workbook::new();
        let worksheet = workbook.add_worksheet();
        let data_map: BTreeMap<Reverse<NaiveDate>, Vec<TheSugars>> = readings(days, filepath).unwrap();
        build_header(worksheet)?;

        let mut row_num = 1;
        for (key, thesugar) in &data_map {
    //        let excel_date = key.to_excel_serial_date();
            let realdate = key.0;
            let date_format = Format::new().set_num_format("yyyy-mm-dd");
            worksheet.write_with_format(row_num,0,&realdate, &date_format)?;
            for thing in thesugar {
                match thing {
                    TheSugars::Morning(m) => {
                        let color = colors(m);
                        worksheet.write_with_format(row_num, 1, *m, &color)?;
                    }
                    TheSugars::Afternoon(m) => {
                        let color = colors(m);
                        worksheet.write_with_format(row_num, 2, *m, &color)?;
                    }
                    TheSugars::Evening(m) => {
                        let color = colors(m);
                        worksheet.write_with_format(row_num, 3, *m, &color)?;
                    }
                    _ => ()
                }
            }
            row_num +=1;
        }
//        let namedate = Local::now().date_naive();
//        let savename = format!("beetus-{namedate}.xlsx");
        // Autofit all columns in the worksheet.
        worksheet.autofit();
        workbook.save(savename)?;
        Ok(())
    }

    #[derive(Debug)]
    pub enum TheSugars {
        Time(i32),
        Morning(i32),
        Afternoon(i32),
        Evening(i32),
        None,
    }


    impl TheSugars {
        fn when(&self, sugar: i32) -> TheSugars {
            match self {
                TheSugars::Time(4..=10) => {
                    TheSugars::Morning(sugar)
                }
                TheSugars::Time(11..=14) => {
                    TheSugars::Afternoon(sugar)
                }
                TheSugars::Time(15..=22) => {
                    TheSugars::Evening(sugar)
                }
                _ => TheSugars::None
            }    
            
        }
    }

    pub fn readings(days: &String, file_path: &str) -> Result<BTreeMap<Reverse<NaiveDate>,Vec<TheSugars>>, Box<dyn Error>> {
        // Path to your CSV file
//        let file_path = "sugars.csv";
        // Indices of the columns you want to print (0-based index)
        let columns_to_print = [0, 1, 3]; 
        
        pub fn convert_days(days: &String) -> i64 {
            let parsed = days.parse::<i64>().unwrap_or(60);
            parsed
        }

        // Create a CSV reader
        let mut rdr = csv::Reader::from_path(file_path)?;

        // A BtreeMap automatically ensures that each date is stored only once
        let mut morphed_tree: BTreeMap<Reverse<NaiveDate>,Vec<TheSugars>> = BTreeMap::new();
    //    let mut temporal_category: Vec<Vec<TheSugars>> = Vec::new();
        // Iterate over each record in the CSV
        for result in rdr.records() {
            let record = result?;
            // Create a vector of the desired fields
            let selected_fields: Vec<&str> = columns_to_print
                .iter()
                .filter_map(|&i| record.get(i))
                .collect();
            let selected_days = convert_days(days);
            let dayswanted = days_ago(selected_days);
            let date_time = Datetime {
                date: selected_fields[0].to_string(),
                time: selected_fields[1].to_string(),
            };
            let date:NaiveDate = date_time.temporaldate();
            let time:NaiveTime  = date_time.temporaltime();
            //We only want to go back so many days (60 by default) TODO: cmd line argument or GUI to change days
            if date > dayswanted {

                let bloodsugar: i32 = selected_fields[2].parse().expect("not a fuckin' number");
                let the_hour: i32 = time.hour() as i32;
                //Give the hour a type of TheSugars which determines if Morning, Afternoon, or Evening.
                let when_was_it = TheSugars::Time(the_hour);
    //           temporal_category.push(vec![when_was_it.when(bloodsugar)]);
                //Build the BTreeMap with the rebuilt rows in descending order with Date, Morning, Afternoon, Evening values we want.
                morphed_tree.entry(Reverse(date)).or_insert(Vec::new()).push(when_was_it.when(bloodsugar));
            }
        }

        Ok(morphed_tree)
    }

    fn build_header(worksheet: &mut Worksheet) -> Result<(), XlsxError> {
        // Create a format for bold and underlined text
        let bold_underline_format = Format::new()
            .set_bold()
            .set_underline(FormatUnderline::Single);
        worksheet.write_with_format(0,0, "Date", &bold_underline_format)?;
        worksheet.write_with_format(0,1, "Before Breakfast", &bold_underline_format)?;
        worksheet.write_with_format(0,2, "Before Lunch", &bold_underline_format)?;
        worksheet.write_with_format(0,3, "Before Dinner", &bold_underline_format)?;
        Ok(())
    }
}