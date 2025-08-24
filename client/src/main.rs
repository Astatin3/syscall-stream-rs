use std::ffi::CString;
use std::io;
use std::net::TcpListener;
use std::time::Duration;
use std::{
    io::{Read, Write},
    net::TcpStream,
    thread,
};

use log::{error, info, trace};
use nix::libc::{self, MAP_ANONYMOUS, MAP_PRIVATE, PROT_READ, PROT_WRITE, user_regs_struct};
use nix::sys::ptrace;
use nix::unistd::Pid;
use subprocess::{Popen, PopenConfig, Redirection};
use syscall_lib::Syscall;
use syscalls::Sysno;

use crate::proc::UserProcess;

mod proc;
mod sleeper;

fn main() -> io::Result<()> {
    pretty_env_logger::formatted_builder()
        .filter_level(log::LevelFilter::Trace)
        .init();

    log::info!("This program has PID: {}", std::process::id());

    // run()?;

    let listener = TcpListener::bind("127.0.0.1:1234").unwrap();

    for stream in listener.incoming() {
        let mut stream = stream.unwrap();

        thread::spawn(move || {
            let _ = handle_connection(&mut stream);
            info!("Connection from {} closed", stream.peer_addr().unwrap());
        });
    }

    Ok(())
}

fn handle_connection(stream: &mut TcpStream) -> Result<(), std::io::Error> {
    info!("Got connection from {}", stream.peer_addr()?);

    // let mut memory = ProgramMemory::default();

    let puppet = create_new_proc();

    loop {
        let mut size_buf = [0u8; 4];
        stream.read_exact(&mut size_buf)?;
        let size = u32::from_be_bytes(size_buf);

        let mut buf = vec![0u8; size as usize];

        stream.read_exact(&mut buf)?;

        let syscall = Syscall::decode(&buf).unwrap();

        // trace!("{:?}", syscall);

        // let result = match decoded {
        //     Syscall::Write(..) => 0,
        //     _ => syscall_exec::execute_syscall(decoded),
        // };

        let args = syscall.to_syscall_args();

        let result = puppet.sys_call(
            args[0], args[1], args[2], args[3], args[4], args[5], args[6],
        );

        let result = match result {
            Ok(n) => n,
            Err(e) => {
                error!("Error: {}", e.to_string());
                return Ok(());
            }
        };

        // ptrace:;

        let result = result.gs as i64;

        // let result: u64 = result.unwrap().rax;

        // result.r

        // let result = 0;

        // ptrace::

        trace!("{:?} -> {:?}", syscall, result);

        let bytes: [u8; 8] = result.to_be_bytes();
        stream.write_all(&bytes)?;
        stream.flush()?;

        // let response = bincode::serialize(&result).unwrap();
        // stream.write_all(&response).unwrap();

        // match decoded {
        //     Message::RequestMemory(addr) => {
        //         let mem_map = memory.lock().unwrap();
        //         let data = mem_map.get(&addr);
        //         let response = bincode::serialize(&data).unwrap();
        //         stream.write_all(&response).unwrap();
        //     }
        //     Message::UpdateMemory(addr, data) => {
        //         let mut mem_map = memory.lock().unwrap();
        //         mem_map.insert(addr, data);
        //         println!("Memory at {} updated.", addr);
        //     }
        //     Message::Syscall(_, _) => {
        //         // The host doesn't execute the syscall.
        //         // It just waits for the result.
        //     }
        //     Message::SyscallReturn(ret, new_mem) => {
        //         println!("Syscall returned with value: {}", ret);
        //         if let Some((addr, data)) = new_mem {
        //             let mut mem_map = memory.lock().unwrap();
        //             mem_map.insert(addr, data);
        //             println!("New memory object created at {}.", addr);
        //         }
        //     }
        // }

        // println!("{:?}", decoded);
    }
}

fn create_new_proc() -> UserProcess {
    //TODO: Improve
    let mut p = Popen::create(
        &["sleep", "9999999999s"],
        PopenConfig {
            // stdout: Redirection::Pipe,
            ..Default::default()
        },
    )
    .unwrap();

    let pid = Pid::from_raw(p.pid().unwrap() as libc::pid_t);

    // Attach to the process
    UserProcess::attach(pid).unwrap()
}

// fn run() -> io::Result<()> {
//     // Refactor out the expect later, but the input should never fail because we know the input does not contain an internal 0 byte.
//     let output_message = CString::new("/tmp").expect("CString::new failed");

//     // We want the bytes of the Cstring.
//     let output_message = output_message.as_bytes();

//     // Allocate 8 bytes of data, i64 is 8 bytes
//     let mut user_memory = user_process
//         .allocate_memory(
//             0,
//             output_message.len() as u64,
//             (PROT_READ | PROT_WRITE) as u64,
//             (MAP_PRIVATE | MAP_ANONYMOUS) as u64,
//             u64::MAX,
//             0,
//         )
//         .unwrap();

//     log::info!("UserMemory Result Address: {:#X}", user_memory.address());

//     // Read the memory and demonstrate it is zero'd out
//     let read = user_process
//         .read_user_memory(&user_memory, user_memory.len() as usize)
//         .unwrap();
//     log::info!("Allocated Memory: {:?}", read);

//     // Write to the memory out cstring
//     user_process
//         .write_user_memory(&mut user_memory, 0, output_message)
//         .unwrap();

//     // We can check if the call succeeded by the resultant rax value.
//     let result = user_process
//         .sys_call(Sysno::chdir, user_memory.address(), 0, 0, 0, 0, 0)
//         .unwrap()
//         .rax;

//     log::info!("Result {result:?}");

//     Ok(())
// }
