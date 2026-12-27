/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use constcat::concat;
use ron::ser::PrettyConfig;
use std::{
    env::args,
    io::{self, ErrorKind},
    path::PathBuf,
    str::FromStr,
};
use wallie_lib::{
    Error,
    communicate::{Message, send_message, send_message_await},
};

const COMMANDS: [&str; 14] = [
    "next", "kill", "reload", "info", "img", "help", "pause", "resume", "toggle", "help", "-h",
    "--help", "img", "mark",
];
const HELP: &str = concat!(env!("CARGO_PKG_NAME"), " v", env!("CARGO_PKG_VERSION"), "

wallie command [options]

Commands:
    help, -h, --help
        Show this help message

    next
        Skip the timer and show new wallpaper

    kill
        Kill the daemon

    reload
        Reparses the wallpaper directory or database

    info [options]
        Get current wallpaper information
        Takes in options:
            -p, --pretty
                Prettyprint
            -j, --json
                Formated as JSON, ignores all other arguments besides -p. Takes precedence over --ron
            -r, --ron
                Formated as RON, ignores all other arguments besides -p
            -w, --wallpaper
                Path to current wallpaper or none
            -d, --duration
                Duration between wallpapers
            -t, --time-left
                Time left till next wallpaper
            -e, --exact
                Specify timings in nanoseconds instead of whole seconds

    img [path]
        Force specific wallpaper

    mark set [mark]
    mark unset [mark]
        Set or unset a mark.

    pause
    resume
    toggle
        Affects the wallpaper change timer flow
");

fn main() {
    let mut unproper = true;
    let mut arg = args().skip_while(|arg| !COMMANDS.contains(&arg.as_str()));

    if let Some(entry) = arg.next() {
        match entry.trim() {
            "info" => info(arg).unwrap(),
            "help" | "-h" | "--help" => println!("{HELP}"),
            "img" => set_image(arg).unwrap(),
            "mark" => mark(arg).unwrap(),
            _ => send_message(convert_str_msg(entry.trim()).unwrap()).unwrap(),
        }
        unproper = false;
    }
    if unproper {
        eprintln!("Unproper arguments!");
    }
}

fn set_image<I: Iterator<Item = String>>(mut arguments: I) -> Result<(), Error> {
    let path = PathBuf::from_str(
        arguments
            .next()
            .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "No wallpaper path provided!"))?
            .as_str(),
    )
    .unwrap_or_default();
    if !path.is_file() {
        return Err(Error::Io(io::Error::new(
            ErrorKind::NotFound,
            "Invalid wallpaper path provided!",
        )));
    }
    send_message(Message::LoadImg(path))
}

fn mark<I: Iterator<Item = String>>(mut arguments: I) -> Result<(), Error> {
    match arguments.next().unwrap_or_default().as_str() {
        "set" => send_message(Message::SetMark(
            arguments.next().unwrap_or_default().trim().to_string(),
        )),
        "unset" => send_message(Message::UnsetMark(
            arguments.next().unwrap_or_default().trim().to_string(),
        )),
        arg => Err(Error::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Invalid argument: {arg}"),
        ))),
    }
}

fn info<I: Iterator<Item = String>>(arguments: I) -> Result<(), Error> {
    let info_args = [
        ("wallpaper", 'w'),
        ("duration", 'd'),
        ("time-left", 't'),
        ("state", 's'),
        ("exact", 'e'),
        ("pretty", 'p'),
        ("json", 'j'),
        ("ron", 'r'),
    ];
    let mut request = Vec::new();
    for arg in arguments {
        request.append(&mut parser(
            arg.strip_prefix('-').ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Invalid argument: {arg}"),
                )
            })?,
            &info_args,
        )?);
    }
    let response = send_message_await(Message::InfoRequest)?;

    if let Message::InfoAnswer(response) = response {
        if request.contains(&"json".to_string()) {
            if request.contains(&"pretty".to_string()) {
                println!("{}", serde_json::to_string_pretty(&response).unwrap());
            } else {
                println!("{}", serde_json::to_string(&response).unwrap());
            }
        } else if request.contains(&"ron".to_string()) {
            if request.contains(&"pretty".to_string()) {
                println!(
                    "{}",
                    ron::ser::to_string_pretty(&response, PrettyConfig::default()).unwrap()
                );
            } else {
                println!("{}", ron::to_string(&response).unwrap());
            }
        } else {
            if request.contains(&"pretty".to_string()) {
                if request.contains(&"wallpaper".to_string())
                    || request.contains(&"duration".to_string())
                    || request.contains(&"time-left".to_string())
                    || request.contains(&"state".to_string())
                {
                    if request.contains(&"wallpaper".to_string()) {
                        if let Some(wallpaper) = response.current_wallpaper {
                            println!("Curent wallpaper path: {}", wallpaper.to_str().unwrap());
                        } else {
                            println!("Wallie does not track current wallpaper!");
                        }
                    }
                    if request.contains(&"duration".to_string()) {
                        if request.contains(&"exact".to_string()) {
                            println!(
                                "Time between wallpapers in nanoseconds: {}ns",
                                response.duration.as_nanos()
                            );
                        } else {
                            println!("Time between wallpapers: {}s", response.duration.as_secs());
                        }
                    }
                    if request.contains(&"time-left".to_string()) {
                        if request.contains(&"exact".to_string()) {
                            println!(
                                "Time till next wallaper in nanoseconds: {}ns",
                                response.time_left.as_nanos()
                            );
                        } else {
                            println!(
                                "Time till next wallpaper: {}s",
                                response.time_left.as_secs()
                            );
                        }
                    }
                    if request.contains(&"state".to_string()) {
                        println!("Playing: {}", if response.playing { "yes" } else { "no" });
                    }
                } else {
                    if let Some(wallpaper) = response.current_wallpaper {
                        println!("Curent wallpaper path: {}", wallpaper.to_str().unwrap());
                    } else {
                        println!("Wallie does not track current wallpaper!");
                    }
                    if request.contains(&"exact".to_string()) {
                        println!(
                            "Time between wallpapers in nanoseconds: {}ns",
                            response.duration.as_nanos()
                        );
                        println!(
                            "Time till next wallaper in nanoseconds: {}ns",
                            response.time_left.as_nanos()
                        );
                    } else {
                        println!("Time between wallpapers: {}s", response.duration.as_secs());
                        println!(
                            "Time till next wallpaper: {}s",
                            response.time_left.as_secs()
                        );
                    }
                    println!("Playing: {}", if response.playing { "yes" } else { "no" })
                }
            } else {
                if request.contains(&"wallpaper".to_string())
                    || request.contains(&"duration".to_string())
                    || request.contains(&"time-left".to_string())
                {
                    if request.contains(&"wallpaper".to_string()) {
                        if let Some(wallpaper) = response.current_wallpaper {
                            println!("{}", wallpaper.to_str().unwrap());
                        } else {
                            println!("none");
                        }
                    }
                    if request.contains(&"duration".to_string()) {
                        if request.contains(&"exact".to_string()) {
                            println!("{}", response.duration.as_nanos());
                        } else {
                            println!("{}", response.duration.as_secs());
                        }
                    }
                    if request.contains(&"time-left".to_string()) {
                        if request.contains(&"exact".to_string()) {
                            println!("{}", response.time_left.as_nanos());
                        } else {
                            println!("{}", response.time_left.as_secs());
                        }
                    }
                    if request.contains(&"state".to_string()) {
                        println!("{}", response.playing);
                    }
                } else {
                    if let Some(wallpaper) = response.current_wallpaper {
                        println!("{}", wallpaper.to_str().unwrap());
                    } else {
                        println!("none");
                    }
                    if request.contains(&"exact".to_string()) {
                        println!("{}", response.duration.as_nanos());
                        println!("{}", response.time_left.as_nanos());
                    } else {
                        println!("{}", response.duration.as_secs());
                        println!("{}", response.time_left.as_secs());
                    }
                    println!("{}", response.playing);
                }
            }
        }
    } else {
        eprintln!("Wrong response body: {response:?}");
    }
    Ok(())
}

fn parser(arg: &str, possible_arguments: &[(&str, char)]) -> Result<Vec<String>, Error> {
    let mut parsed = Vec::new();
    if arg.starts_with('-') {
        let argument = arg.strip_prefix('-').unwrap();
        Ok(vec![
            possible_arguments
                .iter()
                .find(|possible| possible.0 == argument)
                .ok_or_else(|| {
                    io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        format!("Invalid argument: {argument}"),
                    )
                })?
                .0
                .to_string(),
        ])
    } else {
        for each in arg.chars() {
            parsed.push(
                possible_arguments
                    .iter()
                    .find(|possible| possible.1 == each)
                    .ok_or_else(|| {
                        io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            format!("Invalid argument: {each}"),
                        )
                    })?
                    .0
                    .to_string(),
            );
        }
        Ok(parsed)
    }
}

fn convert_str_msg(request: &str) -> Result<Message, Error> {
    match request {
        "kill" => Ok(Message::Kill),
        "next" => Ok(Message::Next),
        "reload" => Ok(Message::Reload),
        "pause" => Ok(Message::SetControlFlow(false)),
        "resume" => Ok(Message::SetControlFlow(true)),
        "toggle" => Ok(Message::ToggleControlFlow),
        _ => Err(wallie_lib::Error::Io(io::Error::new(
            ErrorKind::InvalidInput,
            "Invalid command",
        ))),
    }
}
