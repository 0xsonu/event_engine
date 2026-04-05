use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
};

use super::event::Event;

const EVENT_SIZE: usize = 140;
const PAYLOAD_SIZE: usize = 128;
const TOTAL_EVENTS: usize = 10_000;
pub fn run() -> std::io::Result<()> {
    let mut file = File::create("event.bin")?;
    generate_events(TOTAL_EVENTS, &mut file)?;
    // construct back (deserialize)
    // let de_evt = Event::from_byte(&bytes);
    read_event_file()?;
    Ok(())
}

fn read_event_file() -> std::io::Result<()> {
    let file = File::open("event.bin")?;
    let mut reader = BufReader::new(file);
    let mut buf = [0u8; EVENT_SIZE];

    loop {
        match reader.read_exact(&mut buf) {
            Ok(_) => {
                let cevt = Event::from_byte(&buf);
                println!("EventId: {} | timestamp: {}", cevt.event_id, cevt.timestamp);
            }
            Err(err) => {
                if err.kind() == io::ErrorKind::UnexpectedEof {
                    break;
                } else {
                    eprintln!("{err}");
                    return Err(err);
                }
            }
        }
    }

    Ok(())
}

fn generate_events(n: usize, file: &mut File) -> std::io::Result<()> {
    for i in 0..n {
        let evt = Event {
            event_id: (i + 1) as u32 % 1000,
            timestamp: (i + 1) as u64,
            payload: [(i % 255) as u8; PAYLOAD_SIZE],
        };

        write_to_file(&evt.to_byte(), file)?;
    }
    Ok(())
}

fn write_to_file(bytes: &[u8], file: &mut File) -> std::io::Result<()> {
    file.write_all(&bytes)?;
    file.flush()?;
    Ok(())
}
