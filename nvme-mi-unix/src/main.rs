// SPDX-License-Identifier: GPL-3.0-only
/*
 * Copyright (c) 2025 Code Construct
 */
use std::{
    io::{IoSlice, Read, Write},
    net::Shutdown,
    os::{
        linux::net::SocketAddrExt,
        unix::net::{SocketAddr, UnixStream},
    },
};

use log::LevelFilter;
use mctp::MsgIC;
use nvme_mi_dev::{ManagementEndpoint, PciePort, PortType, Subsystem, SubsystemInfo, TwoWirePort};
use simplelog::{ColorChoice, TermLogger, TerminalMode};

pub struct MockNvmeMiAsyncReqChannel {}

impl mctp::AsyncReqChannel for MockNvmeMiAsyncReqChannel {
    async fn send_vectored(
        &mut self,
        _typ: mctp::MsgType,
        _integrity_check: MsgIC,
        _bufs: &[&[u8]],
    ) -> mctp::Result<()> {
        Result::Ok(())
    }

    async fn recv<'f>(
        &mut self,
        buf: &'f mut [u8],
    ) -> mctp::Result<(mctp::MsgType, MsgIC, &'f mut [u8])> {
        mctp::Result::Ok((mctp::MCTP_TYPE_NVME, MsgIC(true), buf))
    }

    fn remote_eid(&self) -> mctp::Eid {
        todo!()
    }
}

pub struct UnixRespChannel<'a> {
    stream: &'a UnixStream,
}

impl<'a> mctp::AsyncRespChannel for UnixRespChannel<'a> {
    type ReqChannel<'b>
        = MockNvmeMiAsyncReqChannel
    where
        Self: 'b;

    async fn send_vectored(&mut self, _integrity_check: MsgIC, bufs: &[&[u8]]) -> mctp::Result<()> {
        let version: [u8; 4] = 0u32.to_le_bytes();
        let Some(length) = bufs.iter().map(|b| b.len()).reduce(|acc, e| acc + e) else {
            return Err(mctp::Error::TxFailure);
        };
        let length: [u8; 4] = ((length + 1) as u32).to_le_bytes();
        let mut iovs = vec![
            IoSlice::new(&version),
            IoSlice::new(&length),
            IoSlice::new(&[0x84u8]),
        ];
        iovs.append(&mut bufs.iter().map(|b| std::io::IoSlice::new(b)).collect());
        self.stream
            .write_vectored(iovs.as_slice())
            .map_err(|_| mctp::Error::TxFailure)?;
        Ok(())
    }

    fn remote_eid(&self) -> mctp::Eid {
        mctp::Eid(9)
    }

    fn req_channel(&self) -> mctp::Result<Self::ReqChannel<'_>> {
        todo!()
    }
}

fn main() -> std::io::Result<()> {
    if true {
        let _ = TermLogger::init(
            LevelFilter::Debug,
            simplelog::Config::default(),
            TerminalMode::Mixed,
            ColorChoice::Auto,
        );
    }

    let mut subsys = Subsystem::new(SubsystemInfo::environment());
    let ppid = subsys
        .add_port(PortType::Pcie(PciePort::new()))
        .expect("Unable to create PCIe port");
    let ctlrid = subsys
        .add_controller(ppid)
        .expect("Unable to create controller");
    let nsid = subsys
        .add_namespace(1024)
        .expect("Unable to create namespace");
    subsys
        .controller_mut(ctlrid)
        .attach_namespace(nsid)
        .unwrap_or_else(|_| panic!("Unable to attach namespace {nsid:?} to controller {ctlrid:?}"));
    let twpid = subsys
        .add_port(PortType::TwoWire(TwoWirePort::new()))
        .expect("Unable to create TwoWire port");
    let mut mep = ManagementEndpoint::new(twpid);

    let addr = SocketAddr::from_abstract_name(b"nvme-mi-dev")?;
    let listener = std::os::unix::net::UnixListener::bind_addr(&addr)?;
    for mut result in listener.incoming() {
        let Ok(ref mut stream) = result else {
            continue;
        };

        loop {
            {
                let mut version = [0u8; 4];
                if stream.read_exact(&mut version).is_err() {
                    stream.shutdown(Shutdown::Both)?;
                    break;
                };
                let version = u32::from_le_bytes(version);
                if version != 0 {
                    stream.shutdown(Shutdown::Both)?;
                    break;
                }
            }

            let mut length = [0u8; 4];
            let mut msg = [0u8; 4224];
            if stream.read_exact(&mut length).is_err() {
                stream.shutdown(Shutdown::Both)?;
                break;
            };
            let length = u32::from_le_bytes(length) as usize;
            if length > msg.len() {
                stream.shutdown(Shutdown::Both)?;
                break;
            }

            if stream.read_exact(&mut msg[..length]).is_err() {
                stream.shutdown(Shutdown::Both)?;
                break;
            };

            let resp = UnixRespChannel { stream };

            smol::block_on(async {
                mep.handle_async(
                    &mut subsys,
                    &msg[1..length],
                    MsgIC(true),
                    resp,
                    async |_| Ok(()),
                )
                .await;
            })
        }
    }

    Ok(())
}
