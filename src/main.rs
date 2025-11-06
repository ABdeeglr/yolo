use terminal_size::{terminal_size, Width};
mod paint;
use paint::create_message_and_progress_bar;
// use clap::Parser;
use chrono::{Datelike, Local, NaiveDate, Timelike};

/*
#[derive(Parser, Debug)]
#[command(Version, about, long_about = None)]
struct Args {
    /// Your birthday (Format: YYYY-MM-DD)
    #[arg(value_parser = parse_birthday)]
    birthday: NaiveDate,
}

fn parse_birthday(s:&str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|_| format!("Format style error! Use YYYY-MM-DD"))
}
*/

fn main() {

    let this_terminal_width:u32 = get_terminal_width();

    // let args = Args::parser();
    // let birthday = args.birthday;
    //    let now = Local::now();
    // let today = now.date_naive();


    // Section B1
    // let _total_days = (today - birthday).num_days();

    today_bar(this_terminal_width);
    week_bar(this_terminal_width);
    month_bar(this_terminal_width);
    year_bar(this_terminal_width);
    zhong_bar(this_terminal_width);

}


fn get_terminal_width() -> u32 {
    if let Some((Width(w), _)) = terminal_size() {
        w as u32
    } else {
        80
    }
}

fn today_bar(width: u32) {
    
    let now = Local::now();

    let seconds_in_day = 86400.0;
    let today_percent = now.num_seconds_from_midnight() as f64 / seconds_in_day;
    create_message_and_progress_bar(width, today_percent, "* Today *");
}

fn week_bar(width: u32) {
    
    let now = Local::now();
    let today = now.date_naive();
    let seconds_in_day = 86400.0;
    let today_percent = now.num_seconds_from_midnight() as f64 / seconds_in_day;
    let day_of_week = today.weekday().num_days_from_monday() as f64;
    let week_percent = (day_of_week + today_percent) / 7.0;

    create_message_and_progress_bar(width, week_percent, "*  Week *");
}

fn month_bar(width: u32) {
    
    let now = Local::now();
    let today = now.date_naive();
    let day_of_month = today.day() as f64;
    let first_of_this_month = today.with_day(1).unwrap();
    let first_of_next_month = if today.month() == 12 {
        today.with_year(today.year() + 1).unwrap().with_month(1).unwrap().with_day(1).unwrap()
    } else {
        today.with_month(today.month() + 1).unwrap().with_day(1).unwrap()
    };

    let days_in_month = (first_of_next_month - first_of_this_month).num_days() as f64;
    let month_percent = day_of_month / days_in_month;

    create_message_and_progress_bar(width, month_percent, "* Month *");
}

fn year_bar(width: u32) {
    
    let now = Local::now();
    let today = now.date_naive();
    let day_of_year = today.ordinal() as f64;
    let days_in_year = if today.leap_year() { 366.0 } else { 365.0 };
    let year_percent = day_of_year / days_in_year;


    create_message_and_progress_bar(width, year_percent, "*  Year *");
}

// :可以用平均寿命作为上限做一个你什么时候死的进度条
// 中！
// 台中辣！
fn zhong_bar(width: u32) {
    let average_lifetime = 70.0;
    let now = 26.6;

    let percent = now / average_lifetime;
    create_message_and_progress_bar(width, percent, "*中不中 *");   
}
