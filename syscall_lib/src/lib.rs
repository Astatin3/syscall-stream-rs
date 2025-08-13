mod create_syscall;
mod proxy_list;
mod syscall;
mod syscall_num;

const CONFIG: bincode::config::Configuration = bincode::config::standard();

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use bincode::{Decode, Encode};
pub use create_syscall::create_syscall;
pub use proxy_list::syscall_should_proxy;
pub use syscall::Syscall;
pub use syscall_num::Sysno;

#[derive(Debug, PartialEq, Eq, Encode, Decode)]
pub enum Message {
    RequestMemory(isize),         // Request a memory object at a specific address
    UpdateMemory(isize, Vec<u8>), // Update a memory object
    Syscall(isize, [isize; 6]),   // Execute a syscall with arguments
    SyscallReturn(isize, Option<(isize, Vec<u8>)>), // Syscall return value and optional new memory
}

pub type ProgramMemory = Arc<Mutex<HashMap<isize, Vec<u8>>>>;

impl Message {
    pub fn encode(&self) -> Vec<u8> {
        bincode::encode_to_vec(self, CONFIG).unwrap()
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if let Ok((decoded, _)) = bincode::decode_from_slice(&bytes[..], CONFIG) {
            Some(decoded)
        } else {
            None
        }
    }
}
