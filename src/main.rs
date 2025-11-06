use terminal_size::{terminal_size, Width};
use colored::*;



fn main() {
    let total_width = get_terminal_width();
    let today_percent = 0.75;
    // let week_pt = 0.30;

    // Today Progress
    let label = " * Today Progress *";
    let percent_text = format!("{:.2}%", today_percent * 100.0); // For example: 75%

    // Calculate how much spaces non-progress-bar widget will use
    let label_len = label.chars().count() as u32;
    let percent_len = percent_text.chars().count() as u32;
    let chrome_len = label_len + 2 + percent_len;

    let desired_bar_width = 40;
    let bar_width = if (chrome_len + desired_bar_width) > total_width {
        total_width.saturating_sub(chrome_len)
    } else {
        desired_bar_width
    };

    if bar_width < 10 {
        println!("{}{}", label.green(), percent_text.yellow());
    } else {
        let bar = cb(today_percent, bar_width);
        println!("{} {} {}", label.green(), bar, percent_text.yellow());
    }
    
    
}

fn cb(percent: f64, width: u32) -> String {
    create_bar(percent, width)
}

fn create_bar(percent: f64, width: u32) -> String {
    let filled_width = (percent * width as f64).round() as u32;
    let empty_width = width - filled_width;
    let filled_char = "#";

    if (empty_width % 2) == 0 {
        let empty_char = " -";
        format!(
            "[=>{}{}|]",
            filled_char.repeat(filled_width as usize),
            empty_char.repeat((empty_width / 2) as usize)
        )
    } else {
        let empty_char = "- ";
        format!(
            "[=>{} {}|]",
            filled_char.repeat(filled_width as usize),
            empty_char.repeat((empty_width / 2) as usize)
        )
    }
}

fn get_terminal_width() -> u32 {
    if let Some((Width(w), _)) = terminal_size() {
        w as u32
    } else {
        80
    }
}
