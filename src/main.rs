use terminal_size::{terminal_size, Width};
use colored::*;



fn main() {
    
    print!("{}", cb(0.1183, 30));
}

fn cb(percent: f64, width: u32) -> String {
    create_bar(percent, width)
}

fn create_bar(percent: f64, width: u32) -> String {
    let filled_width = (percent * width as f64) as u32;
    let empty_width = width - filled_width;
    let filled_char = "#";

    if (empty_width % 2) == 0 {
        let empty_char = " -";
        format!(
            "[=>]{}{}[%] {:.2}%",
            filled_char.repeat(filled_width as usize),
            empty_char.repeat((empty_width / 2) as usize),
            percent * 100.0
        )
    } else {
        let empty_char = "- ";
        format!(
            "[=>]{} {}[%] {:.2}%",
            filled_char.repeat(filled_width as usize),
            empty_char.repeat((empty_width / 2) as usize),
            percent * 100.0
        )
    }
}

fn get_terminal_width() -> u32 {
    if let some((Width(w), _)) = terminal_size() {
        w as u32
    } else {
        80
    }
}
