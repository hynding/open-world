//! Films made of what happened: the last minute of play kept as a moment, shots cut from
//! moments, each with its own camera, and the file they are put together in.

pub(crate) mod album;
pub(crate) mod avi;
pub(crate) mod keeper;
pub(crate) mod shot;
pub(crate) mod take;

#[cfg(test)]
mod tests;

/// A time as minutes and seconds, such as "1:05".
pub(crate) fn minutes(seconds: f64) -> String {
    let whole = seconds.max(0.0).round() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}
