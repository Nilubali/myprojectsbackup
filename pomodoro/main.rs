//start time
use rodio::{Decoder, MixerDeviceSink, source::Source};
use std::fs::File;
use std::thread;
use std::time::{Duration, Instant};
struct Cli {
    operation: String,
    duration: u64,
}

fn main() {
    let operation = std::env::args().nth(1).expect("No Operation Specified");
    let duration = std::env::args().nth(2).expect("No Duration Specified");

    let duration = duration.parse::<u64>().expect("can't parse");

    let args = Cli {
        operation: operation,
        duration: duration,
    };
    task_starter(&args);
    println!("Your {} Timer Is Over {}", args.operation, args.duration);

    let mut handle =
        rodio::DeviceSinkBuilder::open_default_sink().expect("open default audio stream");
    let player = rodio::Player::connect_new(&handle.mixer());
    let file = File::open("/home/luka/Music/pomodoro.mp3").unwrap();
    let source = Decoder::try_from(file).unwrap();
    handle.mixer().add(source);
    std::thread::sleep(std::time::Duration::from_secs(2));
    handle.log_on_drop(false);
}

fn task_starter(du: &Cli) {
    match du.operation.as_str() {
        "start" => {
            let starter = Instant::now();
            for _seconds in 0..du.duration {
                let elapsed_time = starter.elapsed();
                let time_left = du.duration - elapsed_time.as_secs();
                thread::sleep(Duration::from_secs(1));
                println!("Time Left - {}", time_left);
            }
        }
        "break" => {
            let starter = Instant::now();
            for _seconds in 0..du.duration {
                let elapsed_time = starter.elapsed();
                let time_left = du.duration - elapsed_time.as_secs();
                thread::sleep(Duration::from_secs(1));
                println!("Time Left - {}", time_left);
            }
        }
        "long_break" => {
            let starter = Instant::now();
            for _seconds in 0..du.duration {
                let elapsed_time = starter.elapsed();
                let time_left = du.duration - elapsed_time.as_secs();
                thread::sleep(Duration::from_secs(1));
                println!("Time Left - {}", time_left);
            }
        }
        _ => println!("Need Some Operation"),
    }
}
