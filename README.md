# NVMe-MI Cafe

A place for exchanges between NVMe-MI implementations.

Currently this comprises four components:

- [nvme-cli](https://github.com/linux-nvme/nvme-cli) - NVMe user space tooling for Linux
- [libnvme](https://github.com/linux-nvme/libnvme) - The canonical C implementation of the NVMe standards
- [nvme-mi-dev](https://github.com/CodeConstruct/nvme-mi-dev) - A Rust-based NVMe-MI responder library
- [nvme-mi-unix](nvme-mi-unix) - An `AF_UNIX` transport implementation for NVMe-MI, based on `nvme-mi-dev`

## Use

Issuing `make test` will build and test all the components against each other,
taking care of the integration problems.

## Implementation note

The combination of abstract `AF_UNIX` sockets and `SOCK_SEQPACKET` appears to
not yet be easily dealt with in Rust. Instead, use `SOCK_STREAM` and frame the
message with a version and length.
