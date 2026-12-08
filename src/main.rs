#![forbid(unsafe_code)]
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("set") if args.len() > 3 => match args[3].parse::<u32>() {
            Ok(p) => match lamp::set_percent(&args[2], p) {
                Ok(()) => println!("{} set to {}%", args[2], p),
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            },
            Err(_) => {
                eprintln!("percent must be integer 0-100");
                std::process::exit(2);
            }
        },
        Some("ddc") => println!("ddc backend: {:?}", lamp::ddc_backend()),
        Some("als") => {
            for d in lamp::als_devices() {
                println!("{d}");
            }
        }
        _ => {
            for d in lamp::live() {
                println!(
                    "{}: {}/{} ({}%) power={:?}",
                    d.name,
                    d.actual_brightness,
                    d.max_brightness,
                    d.percent(),
                    d.bl_power
                );
            }
            println!(
                "ddc={:?} als={}",
                lamp::ddc_backend(),
                lamp::als_devices().len()
            );
        }
    }
}
