// #[cfg(target_os = "linux")]
// use nix::sys::ptrace;
// #[cfg(target_os = "linux")]
// use nix::unistd::Pid;

// #[cfg(target_os = "linux")]
// fn read_buffer_with_ptrace(
//     pid: i32,
//     addr: usize,
//     count: usize,
// ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
//     let pid = Pid::from_raw(pid);
//     let mut buffer = Vec::with_capacity(count);

//     // ptrace reads in word-sized chunks (usually 8 bytes on 64-bit systems)
//     let word_size = std::mem::size_of::<usize>();
//     let mut current_addr = addr;
//     let mut bytes_read = 0;

//     while bytes_read < count {
//         let word = ptrace::read(pid, current_addr as ptrace::AddressType)?;
//         let word_bytes = word.to_ne_bytes();

//         let bytes_to_copy = std::cmp::min(word_size, count - bytes_read);
//         buffer.extend_from_slice(&word_bytes[..bytes_to_copy]);

//         current_addr += word_size;
//         bytes_read += bytes_to_copy;
//     }

//     buffer.truncate(count);
//     Ok(buffer)
// }
