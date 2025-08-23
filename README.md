TODO:
[ ] - Copy memory over network

Server:
  [x] - Intercept syscalls
  [x] - Transmit syscalls over network
  [x] - Read memory from buffers.
  [ ] - Mutate syscalls into Rust
  [ ] - Figure out which system calls should be forwarded and not

Mimic:
  [x] - Execute syscalls
  [ ] - Mutate syscalls back into C
  [ ] - Create subprocess and mimic system calls in it.
