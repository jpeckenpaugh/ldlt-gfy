//! `graphify-cli`: native host wrapper around `graphify-core` and `graphify-parse`.

mod host_std;

use graphify_core::abi::HostAbi;

fn main() {
    let host = host_std::StdHost::new(".");
    let _ = host.now_ms();
}
