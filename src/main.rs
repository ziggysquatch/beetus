//! # Beetus
//!
//! An application to convert readings from the mytouch AccuCheck Guide blood sugar 
//! readings as a CSV file and make a spreadsheet showing fasting readings for 
//! before breakfast, lunch, and dinner.

use std::{collections::BTreeMap, error::Error};
use std::cmp::Reverse;
use chrono::{NaiveDate, NaiveTime, Duration, Local, Timelike};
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

fn days_ago(days: i64) -> NaiveDate {
    let today = Local::now().date_naive(); // Or Utc::now().date_naive();
    let sixty_days_ago = today - Duration::days(days);
    sixty_days_ago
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

fn spreadsheet(data_map: BTreeMap<Reverse<NaiveDate>,Vec<TheSugars>>) -> Result<(), XlsxError> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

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
    let namedate = Local::now().date_naive();
    let savename = format!("beetus-{namedate}.xlsx");
    // Autofit all columns in the worksheet.
    worksheet.autofit();
    workbook.save(savename)?;
    Ok(())
}

#[derive(Debug)]
enum TheSugars {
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

fn readings() -> Result<BTreeMap<Reverse<NaiveDate>,Vec<TheSugars>>, Box<dyn Error>> {
    // Path to your CSV file
    let file_path = "sugars.csv";
    // Indices of the columns you want to print (0-based index)
    let columns_to_print = [0, 1, 3]; 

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
        let dayswanted = days_ago(60);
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


fn main() -> Result<(), XlsxError> {
    let data_map: BTreeMap<Reverse<NaiveDate>, Vec<TheSugars>> = readings().unwrap();
    spreadsheet(data_map)?;
    Ok(())
}