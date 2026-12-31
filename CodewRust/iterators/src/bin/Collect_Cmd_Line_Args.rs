//Shishir Khanal
//Dec 26, 2026
//Handling command line arguments
//cargo run --bin Collect_Cmd_Line_Args -- Hello World -> argument for the program
//cargo run --bin Collect_Cmd_Line_Args Hello World -> will also work
//cargo run --bin Collect_Cmd_Line_Args --release -> argument for cargo

//cargo run --bin Collect_Cmd_Line_Args rust.mp4 false true
//cargo run --bin Collect_Cmd_Line_Args rust.mp4 true

//Video Player App: 
//Args: video File name, Subtitles (bool), High Definition (bool)

use std::env;
use std::process;

#[derive(Debug)]
struct Settings{
    video_file: String,
    subtitles: bool,
    high_definition: bool
}

fn main(){
    //let args = env::args();

    // for arg in args{
    //     println!("{arg}");
    // }

    let settings = collect_settings();
    println!("{settings:?}");
}

fn collect_settings() -> Settings {
    //target/debug/Collect_Cmd_Line_Args(skip) rust.mp4 true false nonsense(skip)
    let mut args = env::args().skip(1).take(3);
    let video_file = args.next().unwrap_or_else(|| {
        eprintln!("No video file specified!");
        process::exit(1);
    });

    let mut settings = args.map(|setting| setting.parse::<bool>().unwrap_or(false));
    let subtitles = settings.next().unwrap_or(false);
    let high_definition = settings.next().unwrap_or(false);

    Settings{
        video_file,
        subtitles,
        high_definition
    }
}