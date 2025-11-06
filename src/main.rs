use terminal_size::{terminal_size, Width};

mod paint;
use paint::create_message_and_progress_bar;


fn main() {
    
    let width = get_terminal_width();

    create_message_and_progress_bar(width, 0.182, "* Hello *");
    create_message_and_progress_bar(width, 0.293, "* World *");
    create_message_and_progress_bar(width, 0.552, "* Fuck  *");
    create_message_and_progress_bar(width, 0.721, "*   You *");
}


fn get_terminal_width() -> u32 {
    if let Some((Width(w), _)) = terminal_size() {
        w as u32
    } else {
        80
    }
}
