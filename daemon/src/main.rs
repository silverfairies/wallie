/*
Copyright (C) 2026 SilverFairies

This file is part of Wallie.

Wallie is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

Wallie is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with Wallie. If not, see <https://www.gnu.org/licenses/>.
*/

use std::{
    io::{self, BufReader, Read, Write},
    thread::sleep,
    time::{Duration, Instant},
};

use constcat::concat;
use interprocess::local_socket::{
    GenericNamespaced, ListenerNonblockingMode, ListenerOptions, ToNsName, traits::Listener,
};
use wallie_lib::{
    Error,
    communicate::{Message, serialise},
};

mod manager;
use manager::Manager;

mod dataset;

mod renderers;

const HELP: &str = concat!(env!("CARGO_PKG_NAME"), " v", env!("CARGO_PKG_VERSION"), "

wallie-daemon [options]

Options:
    -h, --help
        Show this help message
    --simple [options] /path/to/wallpaper/directory
        Iterate through random images in a directory and its subdirectories without applying any rules
        Takes in options:
            -d integer
                The duration between wallpaper changes in seconds (default: 300 seconds)

            -r renderer
                Backend for displaying wallpapers. One of awww, swaybg, plasma, feh, auto (default: auto, if can't find anything, then default to feh on X, otherwise swaybg)

");

fn main() -> Result<(), Error> {
    /*eprintln!(
        "{:#?}",
        ron::de::from_str::<Database>(
            read_to_string(home_dir().unwrap().join(".config/wallie/database.ron"))
                .unwrap()
                .as_str()
        )
    );*/
    let get_manager = Manager::new_from_args();
    if let Ok(mut manager) = get_manager {
        manager.run()?;

        let printname = "wallie.sock";
        let name = printname.to_ns_name::<GenericNamespaced>()?;

        let listener = match ListenerOptions::new().name(name).create_sync() {
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                eprintln!(
                    "Error: could not start server because the socket file is \
               occupied. Please check if {printname} is in use by another \
               process and try again."
                );
                return Err(Error::Io(e));
            }
            x => x?,
        };

        eprintln!("Server running at {printname}");
        listener.set_nonblocking(ListenerNonblockingMode::Accept)?;

        let mut living = true;

        while living {
            let frame_start = Instant::now();
            let socket = listener.accept();

            if let Ok(request) = socket {
                let mut buffer = String::new();
                BufReader::new(request).read_to_string(&mut buffer)?;
                let request_deser = wallie_lib::communicate::deserialise(&buffer);
                if let Ok(request_text) = request_deser {
                    match request_text.0 {
                        Message::Kill => living = false,
                        Message::Next => manager.next_picture(true)?,
                        Message::Reload => manager.init_pictures()?,
                        Message::InfoRequest => listener.accept()?.write_all(
                            serialise(Message::InfoAnswer(manager.get_info()))
                                .unwrap()
                                .as_bytes(),
                        )?,
                        Message::SetControlFlow(set) => {
                            if set {
                                manager.resume()
                            } else {
                                manager.pause()
                            }
                        }
                        Message::ToggleControlFlow => manager.toggle(),
                        Message::LoadImg(img) => manager.set_img(img.as_path())?,
                        Message::SetMark(mark) => manager.set_mark(mark),
                        Message::UnsetMark(mark) => manager.unset_mark(mark),
                        _ => manager.next_picture(false)?,
                    }
                } else {
                    eprintln!("Garbled request: {:?}", request_deser);
                }
            } else {
                manager.next_picture(false)?;
            }
            /*dprint(format!(
                "Cycle length: ~{}ms",
                Instant::now()
                    .saturating_duration_since(frame_start)
                    .as_millis()
            ));*/
            sleep(
                Duration::from_millis(50)
                    .saturating_sub(Instant::now().saturating_duration_since(frame_start)),
            );
        }
    } else if let Err(err) = get_manager {
        println!("{}\n{}", err, HELP);
    }
    Ok(())
}
