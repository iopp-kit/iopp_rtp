# iopp_rtp

RTP **carriage** kit. Contracts and protocol helpers only.

## Coverage

| Area | Types |
|------|--------|
| Realtime packet | `RtpHeader`, `RtpPacket`, `SendPacket`, `RecvPacket` |
| Control port | `SyncPacket`, `RetransmitRequest`, retransmit reply, `ControlInput` |
| Buffered TCP | `BufferedHeader`, `BufferedPacket`, `frame_buffered`, `BufferedFrameDecoder` |
| Time / sequence | `RtpTimestamp`, `RtpClock`, sequence wrap helpers |
| Seal ports | `SealPacket` (including nonce counter), `OpenPacket`, `OpenedPacket` |
| Policy | backlog, sync interval, reply budgets, conceal/reorder, dropout/misorder |
| Sans-io ports | `PushRealtime`, `ReceiveRealtime`, `ReceiveBuffered`, `RealtimeAction` |
| Health | push, receive, buffered, playout, and assembled stream counters; rates; samplers; stress tiers |
| Errors | `RtpError` keeps parse, decrypt, timeout, and socket reasons, then maps onto `iopp_core::ErrorKind` |
| Deadline | `RecvDeadline` is the concrete receive window over `iopp_core::Deadline`; `RecvPacket::set_recv_deadline` applies it |

Vendor senders, sockets, and ciphers stay in adapters. Mapping for one AirPlay stack: [docs/cidermill-integration.md](docs/cidermill-integration.md).

AirPlay products import through **`iopp_ap`**: `use iopp_ap::rtp::…`.
