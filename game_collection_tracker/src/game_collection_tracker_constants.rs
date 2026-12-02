//! Game Collection Tracker Constant Definitions
//!
/// when user enters [ABORT_COMMAND], during an input, the input is aborted
pub const ABORT_COMMAND: &str = "abort!";
/// when user enters [ALL_COMMAND], during an input selection, all options are selected
pub const ALL_COMMAND: &str = "all!";
/// when user fails to enter valid input [MAX_INPUT_ATTEMPTS] times, during an input, the input is
/// aborted
pub const MAX_INPUT_ATTEMPTS: usize = 3;
