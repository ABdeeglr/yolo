use terminal_size::{terminal_size, Width};
mod paint;
use paint::create_message_and_progress_bar;
use clap::Parser;
use chrono::{Datelike, Local, NaiveDate, Timelike};
use colored::Colorize;

#[derive(Parser, Debug)]
#[command(version="0.1", about, long_about = None)]
struct Args {
    /// Your birthday (Format: YYYY-MM-DD)
    #[arg(value_parser = parse_birthday)]
    birthday: NaiveDate,
}

fn parse_birthday(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map_err(|e| format!("日期格式无效 '{}': {}", s, e))
}


fn main() {
    let this_terminal_width:u32 = get_terminal_width();
        
    let args = Args::parse();
    let birthday = args.birthday;
    let now = Local::now();
    let today = now.date_naive();
    let total_days = (today - birthday).num_days();
    let mut next_birthday = birthday.with_year(today.year());
    
    // 如果今年的生日已经过了，则计算明年的生日
    if let Some(nbday) = next_birthday {
        if nbday < today {
             next_birthday = birthday.with_year(today.year() + 1);
        }
    } else {
        // 处理闰年2月29日出生，但今年不是闰年的情况
        // 简单处理：如果 `with_year` 失败，直接用下一年的
        next_birthday = birthday.with_year(today.year() + 1);
    }

    let days_until_birthday = if let Some(nbday) = next_birthday {
        (nbday - today).num_days()
    } else {
        0
    };


    println!(
        " * 您已在地球上度过了 {} 天。",
        total_days.to_string().bold().yellow()
    );

    if days_until_birthday == 0 {
        println!("{}", "🎉🎉🎉 生 日 快 乐！🎉🎉🎉".bold().magenta());
    } else {
        println!(
            " * 距离您的下一个生日还有 {} 天。",
            days_until_birthday.to_string().bold().green()
        );
    }

    
    // Painting Area

    today_bar(this_terminal_width);
    week_bar(this_terminal_width);
    month_bar(this_terminal_width);
    year_bar(this_terminal_width);
    zhong_bar(this_terminal_width, total_days);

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
fn zhong_bar(width: u32, total_days: i64) {
    let average_lifetime = 25550.0;
    let percent = total_days as f64 / average_lifetime;
    create_message_and_progress_bar(width, percent, "*中不中 *");   
}
