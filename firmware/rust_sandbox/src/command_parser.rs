use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScriptParseError {
    #[error("invalid script opcode")]
    InvalidOpcode,
    #[error("script checksum mismatch")]
    ChecksumMismatch,
    #[error("script exceeds max instruction limit")]
    TooLong,
}

#[derive(Debug, Clone)]
pub enum ScriptOpcode {
    BusCall(u8, u8),
    BusHold,
    BusRelease,
    DelayMs(u32),
    ServoSet(u8, u16),
}

pub struct ScriptVm {
    pc: usize,
    instructions: Vec<ScriptOpcode>,
}

impl ScriptVm {
    pub fn new(raw_bin: &[u8], expect_checksum: u32) -> Result<Self, ScriptParseError> {
        let calc_sum = raw_bin.iter().fold(0u32, |acc, &b| acc.wrapping_add(b as u32));
        if calc_sum != expect_checksum {
            return Err(ScriptParseError::ChecksumMismatch);
        }
        if raw_bin.len() > 256 {
            return Err(ScriptParseError::TooLong);
        }
        let mut inst = Vec::new();
        let mut idx = 0;
        while idx < raw_bin.len() {
            match raw_bin[idx] {
                0x01 => {
                    if idx + 2 >= raw_bin.len() { break; }
                    let node = raw_bin[idx+1];
                    let prio = raw_bin[idx+2];
                    inst.push(ScriptOpcode::BusCall(node, prio));
                    idx +=3;
                }
                0x02 => {
                    inst.push(ScriptOpcode::BusHold);
                    idx +=1;
                }
                0x03 => {
                    inst.push(ScriptOpcode::BusRelease);
                    idx +=1;
                }
                0x04 => {
                    if idx +4 >= raw_bin.len() { break; }
                    let ms = u32::from_be_bytes(raw_bin[idx+1..idx+5].try_into().unwrap());
                    inst.push(ScriptOpcode::DelayMs(ms));
                    idx +=5;
                }
                0x05 => {
                    if idx +3 >= raw_bin.len() { break; }
                    let sid = raw_bin[idx+1];
                    let ang = u16::from_be_bytes(raw_bin[idx+2..idx+4].try_into().unwrap());
                    inst.push(ScriptOpcode::ServoSet(sid, ang));
                    idx +=4;
                }
                _ => return Err(ScriptParseError::InvalidOpcode),
            }
        }
        Ok(Self { pc:0, instructions: inst })
    }

    pub fn step(&mut self) -> Option<&ScriptOpcode> {
        if self.pc >= self.instructions.len() {
            return None;
        }
        let op = &self.instructions[self.pc];
        self.pc +=1;
        Some(op)
    }
}
