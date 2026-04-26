/* this program create a file, reads it and then appends data to it
 *
 * ref: https://doc.rust-lang.org/std/fs/struct.File.html */
use std::fs::{File, OpenOptions};
use std::io::{BufReader, prelude::*};
use std::time::{SystemTime, UNIX_EPOCH};

const FILENAME: &str = "file.txt";

fn main() {
    let data: String = match File::open(FILENAME) {
        Ok(file) => {
            /* read file */
            let mut reader = BufReader::new(file);
            let mut _data = String::new();
            match reader.read_to_string(&mut _data) {
                Ok(_) => {}
                Err(error) => {
                    eprintln!("{}: {}", FILENAME, error);
                    return;
                }
            }
            _data
        }
        Err(error) => {
            eprintln!("{}: {}", FILENAME, error);
            match File::create(FILENAME) {
                Ok(f) => {
                    /* write into file */
                    let mut file = f;
                    match file.write_all(b"First line\n") {
                        Ok(_) => {
                            return;
                        }
                        Err(error) => {
                            eprintln!("{}: {}", FILENAME, error);
                            return;
                        }
                    }
                }
                Err(_error) => {
                    eprintln!("{}: {}", FILENAME, _error);
                    return;
                }
            }
        }
    };
    println!("data: {}", data);
    match OpenOptions::new().append(true).open(FILENAME) {
        Ok(f) => {
            /* append to file */
            let mut file = f;
            let now = SystemTime::now();
            match writeln!(
                file,
                "New line {:?}",
                now.duration_since(UNIX_EPOCH).unwrap().as_secs()
            ) {
                Ok(_) => {}
                Err(error) => {
                    eprintln!("{}: {}", FILENAME, error);
                    return;
                }
            }
        }
        Err(error) => {
            eprintln!("{}: {}", FILENAME, error);
            return;
        }
    };
}
