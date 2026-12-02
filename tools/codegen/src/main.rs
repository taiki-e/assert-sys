// SPDX-License-Identifier: Apache-2.0 OR MIT

#![allow(
    clippy::assigning_clones,
    clippy::collapsible_else_if,
    clippy::enum_glob_use,
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    clippy::wildcard_imports
)]

#[cfg(unix)]
mod ffi;

use std::path::Path;

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR").strip_suffix("tools/codegen").unwrap())
}

fn main() {
    #[cfg(unix)]
    ffi::generate();
}
