use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    thread,
};

use iced::widget::image::Handle;
use wallie_lib::{dataset::Wallpaper, dprint};

pub fn generate_img_handles(imgs: &[Wallpaper]) -> HashMap<PathBuf, Handle> {
    eprintln!("Please wait for all the imges to be loaded!");
    let mut picture_handles = HashMap::new();

    let max_threads = if thread::available_parallelism()
        .expect("Failed to query number of logical cpus!")
        .get()
        - 2
        == 0
    {
        1
    } else {
        thread::available_parallelism()
            .expect("Failed to query number of logical cpus!")
            .get()
            - 2
    };
    let mut imgs_pointer = 0;

    let mut threads: Vec<thread::JoinHandle<(PathBuf, Handle)>> = Vec::new();
    while imgs_pointer < imgs.len() || threads.len() > 0 {
        //dprint(format!("Threads: {}", threads.len()));
        if threads.len() < max_threads && imgs_pointer < imgs.len() {
            let path = imgs.get(imgs_pointer).unwrap().get_path().to_path_buf();
            threads.push(thread::spawn(|| {
                let thumbnail = get_thumbnail(&path);
                (path, thumbnail)
            }));
            imgs_pointer += 1;
        }
        let iterator = 0..threads.len();

        for thread in iterator.rev() {
            //dprint(format!("Checking thread number {thread}"));
            if threads
                .get(thread)
                .expect(
                    format!(
                        "Failed to find thread {thread}. Length of thread array: {}",
                        threads.len()
                    )
                    .as_str(),
                )
                .is_finished()
            {
                let (path, handle) = threads
                    .swap_remove(thread)
                    .join()
                    .expect("A thread failed to downscale the image!");
                picture_handles.insert(path, handle);
            }
        }
    }

    for _ in 0..max_threads {
        _ = thread::spawn(|| {}).join();
    }
    dprint(format!("Available threads: {max_threads}"));

    eprintln!("Images loaded!");
    picture_handles
}

pub fn get_thumbnail(img: &Path) -> Handle {
    //This is a sollution to the memory problem, but it takes up to 30s untill the first frame. I
    //will attempt doing async to load them in the background.
    dprint(format!("Generating a handle for: {img:?}"));
    let thumbnail = image::open(img).unwrap().thumbnail(256, 256).to_rgba8();
    let (width, height) = thumbnail.dimensions();
    dprint(format!("Done generating a handle for: {img:?}"));
    Handle::from_rgba(width, height, thumbnail.into_raw())
    /*Handle::from_path(img)*/ //These both approaches create a weird hog on the merrory eating up to
    //9GB of RAM. No RAM monitoring programs report this properly.
    /*Handle::from_bytes(fs::read(img).unwrap())*/ //Also, this approach has 4 times as much of
    //*reported* RAM usage
}
