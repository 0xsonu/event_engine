use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
};

use super::event::Event;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};

const EVENT_SIZE: usize = 140;
const PAYLOAD_SIZE: usize = 128;
const TOTAL_EVENTS: usize = 10_000;
pub fn run() -> std::io::Result<()> {
    let file = File::create("event.bin.gz")?;
    generate_events(TOTAL_EVENTS, file)?;
    // construct back (deserialize)
    // let de_evt = Event::from_byte(&bytes);
    read_event_file()?;
    Ok(())
}

fn read_event_file() -> std::io::Result<()> {
    let file = File::open("event.bin.gz")?;
    let decoder = GzDecoder::new(file);
    let mut reader = BufReader::new(decoder);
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

fn generate_events(n: usize, file: File) -> std::io::Result<()> {
    let mut encoder = GzEncoder::new(file, Compression::best());
    for i in 0..n {
        let evt = Event {
            event_id: (i + 1) as u32 % 1000,
            timestamp: (i + 1) as u64,
            payload: [(i % 255) as u8; PAYLOAD_SIZE],
        };

        write_to_file(&evt.to_byte(), &mut encoder)?;
    }

    encoder.finish()?;
    Ok(())
}

fn write_to_file(bytes: &[u8], file: &mut GzEncoder<File>) -> std::io::Result<()> {
    file.write_all(&bytes)?;

    Ok(())
}
