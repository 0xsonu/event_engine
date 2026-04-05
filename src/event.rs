const PAYLOAD_SIZE: usize = 128;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub event_id: u32,
    pub timestamp: u64,
    pub payload: [u8; PAYLOAD_SIZE],
}

impl Event {
    pub fn to_byte(&self) -> [u8; 140] {
        let mut buf = [0u8; 140];

        buf[0..8].copy_from_slice(&self.timestamp.to_le_bytes());
        buf[8..12].copy_from_slice(&self.event_id.to_le_bytes());
        buf[12..].copy_from_slice(&self.payload);
        buf
    }

    pub fn from_byte(bytes: &[u8]) -> Self {
        let mut payload = [0u8; PAYLOAD_SIZE];

        payload.copy_from_slice(&bytes[12..]);
        Event {
            event_id: u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            timestamp: u64::from_le_bytes(bytes[0..8].try_into().unwrap()),
            payload,
        }
    }
}
