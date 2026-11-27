mod archive;
mod install;
mod network;
mod release;

pub use install::install;

#[cfg(test)]
pub(crate) use archive::extract_single_binary;
#[cfg(test)]
pub(crate) use network::verify_file_digest;
#[cfg(test)]
pub(crate) use release::{is_official_asset_url, parse_release_payload};
