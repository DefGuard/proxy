use std::sync::Arc;

use defguard_version::Version;
use tokio::sync::mpsc;

use crate::proto::LogEntry;

mod acme;
pub mod assets;
pub mod config;
mod enterprise;
mod error;
pub mod grpc;
mod handlers;
pub mod http;
mod listener;
pub mod logging;
mod setup;

#[cfg(test)]
mod tests;

pub(crate) mod generated {
    pub(crate) mod defguard {
        pub(crate) mod proxy {
            pub(crate) mod v2 {
                tonic::include_proto!("defguard.proxy.v2");
            }
        }

        pub(crate) mod common {
            pub(crate) mod v2 {
                tonic::include_proto!("defguard.common.v2");
            }
        }

        pub(crate) mod enterprise {
            pub(crate) mod attestation {
                pub(crate) mod v2 {
                    tonic::include_proto!("defguard.enterprise.attestation.v2");
                }
            }

            pub(crate) mod posture {
                pub mod v2 {
                    tonic::include_proto!("defguard.enterprise.posture.v2");
                }
            }
        }

        pub(crate) mod client_common {
            pub(crate) mod v2 {
                tonic::include_proto!("defguard.client_common.v2");
            }
        }

        pub mod client_types {
            tonic::include_proto!("defguard.client_types");
        }
    }
}

pub(crate) mod proto {
    pub(crate) use crate::generated::defguard::{
        client_common::v2::*, client_types::*, common::v2::*, enterprise::posture::v2::*,
        proxy::v2::*,
    };
}

#[macro_use]
extern crate tracing;

pub static VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "+", env!("VERGEN_GIT_SHA"));
pub const MIN_CORE_VERSION: Version = Version::new(2, 1, 0);

type LogsReceiver = Arc<tokio::sync::Mutex<mpsc::Receiver<LogEntry>>>;
