use std::{
    fs::File,
    io::{self, Write},
};

const FILENAME: &'static str = "/tmp/sleeper";

pub fn create_sleeper() -> io::Result<()> {
    // ELF header for x86_64 Linux executable
    let mut binary_bytes = Vec::new();

    // ELF Magic number and identification
    binary_bytes.extend_from_slice(&[
        0x7f, 0x45, 0x4c, 0x46, // ELF magic
        0x02, // 64-bit
        0x01, // Little endian
        0x01, // ELF version
        0x00, // System V ABI
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Padding
    ]);

    // ELF header continuation
    binary_bytes.extend_from_slice(&[
        0x02, 0x00, // Executable file
        0x3e, 0x00, // x86_64
        0x01, 0x00, 0x00, 0x00, // Version 1
    ]);

    // Entry point (0x401000)
    binary_bytes.extend_from_slice(&[0x00, 0x10, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00]);

    // Program header offset (64 bytes)
    binary_bytes.extend_from_slice(&[0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    // Section header offset (0 - no sections)
    binary_bytes.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);

    // Flags, header size, program header size, program header count
    binary_bytes.extend_from_slice(&[
        0x00, 0x00, 0x00, 0x00, // Flags
        0x40, 0x00, // ELF header size (64 bytes)
        0x38, 0x00, // Program header size (56 bytes)
        0x01, 0x00, // Program header count (1)
        0x00, 0x00, // Section header size
        0x00, 0x00, // Section header count
        0x00, 0x00, // String table index
    ]);

    // Program header (LOAD segment)
    binary_bytes.extend_from_slice(&[
        0x01, 0x00, 0x00, 0x00, // PT_LOAD
        0x05, 0x00, 0x00, 0x00, // PF_X | PF_R (executable + readable)
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Offset in file
        0x00, 0x10, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, // Virtual address
        0x00, 0x10, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, // Physical address
        0x78, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Size in file
        0x78, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Size in memory
        0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // Alignment
    ]);

    // Pad to entry point (0x401000 - current position)
    while binary_bytes.len() < 0x1000 {
        binary_bytes.push(0x00);
    }

    // Assembly code that loops and sleeps
    // This is x86_64 assembly for:
    // loop:
    //   mov rax, 35        ; sys_nanosleep
    //   mov rdi, timespec  ; pointer to timespec struct
    //   mov rsi, 0         ; remaining time (NULL)
    //   syscall
    //   jmp loop
    //
    // timespec struct (1 second sleep):
    //   .quad 1  ; seconds
    //   .quad 0  ; nanoseconds

    binary_bytes.extend_from_slice(&[
        // Main loop
        0x48, 0xc7, 0xc0, 0x23, 0x00, 0x00, 0x00, // mov rax, 35 (sys_nanosleep)
        0x48, 0xc7, 0xc7, 0x18, 0x10, 0x40, 0x00, // mov rdi, 0x401018 (timespec address)
        0x48, 0x31, 0xf6, // xor rsi, rsi (NULL)
        0x0f, 0x05, // syscall
        0xeb, 0xf1, // jmp -15 (back to mov rax, 35)
        // timespec struct at 0x401018
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 1 second
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, // 0 nanoseconds
    ]);

    // Write the binary to /tmp
    let mut file = File::create(FILENAME)?;
    file.write_all(&binary_bytes)?;

    // Make it executable
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = file.metadata()?.permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(FILENAME, perms)?;
    }

    Ok(())
}
