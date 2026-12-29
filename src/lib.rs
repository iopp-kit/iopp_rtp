//! RTP carriage kit covering realtime packets, control-port sync/retransmit,
//! buffered TCP framing, seal/open ports, sans-io send/receive ports, clocks,
//! and full carriage counters.
//!
//! Contracts and protocol helpers only. Sockets, ciphers, and vendor senders stay
//! in adapters.
//!
//! ```
//! use iopp_rtp::{format_push_carriage_detail, PushCarriageSampler, ReplayCounters};
//! use std::time::{Duration, Instant};
//!
//! let mut sampler = PushCarriageSampler::default();
//! let t0 = Instant::now();
//! assert!(sampler.maybe_sample(ReplayCounters::default(), t0).is_none());
//! let sample = sampler
//!     .maybe_sample(
//!         ReplayCounters { retransmit_requests: 16, ..Default::default() },
//!         t0 + Duration::from_secs(120),
//!     )
//!     .expect("sample window");
//! assert!(format_push_carriage_detail(&sample.rates).contains("stress="));
//! ```

mod buffered;
mod carriage;
mod clock;
mod control;
mod error;
mod packet;
mod policy;
mod ports;
mod seal;
mod stats;

pub use buffered::*;
pub use carriage::*;
pub use clock::*;
pub use control::*;
pub use error::*;
pub use packet::*;
pub use policy::*;
pub use ports::*;
pub use seal::*;
pub use stats::*;
