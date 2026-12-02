//! Game Collection Tracker Helper Function Definitions
//!
//! Provides functions which...
//!
//! - clear terminal console
//! - await and ignore user input
//! - provide user input with optional value or abort value, for multiple types
//! - output abort operation statement
use std::error::Error;

use crate::rating::Rating;
use crate::game_collection_tracker_constants::*;
use crate::game_collection_tracker_types::*;

/// create the effect of a cleared console with an ANSI escape sequences
///
/// (clear console & move cursor to start)
pub fn clear_console() {
    print!("\x1B[2J");
    print!("\x1b[1;1H");
}

/// read `stdin` into a throwaway `String` to prevent clearing console before user is ready to
/// continue
pub fn await_return() -> Result<(), Box<dyn Error>> {
    println!();
    println!("Press Return to Continue.");
    std::io::stdin().read_line(&mut String::new())?;
    Ok(())
}

/// prompts user with given string, then awaits user input, when newline character entered, returns
/// the following based on the inputted string:
///
/// if io error then return error
/// 
/// if only newline char entered, return Value(None)
///
/// if [ABORT_COMMAND] entered, return Value(Abort)
///
/// otherwise
///
/// return Value(Some(entered_string))
///
pub fn input_string(prompt_str: &str) -> Result<Input<String>, Box<dyn Error>> {
    let mut out_string: String = String::new();

    print!("{}", prompt_str);

    // output contents of buffer to console
    // stdout is automatically buffered on `\n`
    // however using `print!` instead of `println!` (which inserts a `\n` and flushes the buffer)
    // allows the input to be on the same line as the prompt
    std::io::Write::flush(&mut std::io::stdout()).map_err(|e| format!("Input aborted. Failed to flush terminal buffer. {e}"))?;

    std::io::stdin()
        .read_line(&mut out_string)
        .map_err(|e| format!("Input aborted. Failed to read input. {e}"))?;

    let out_string = out_string.trim().to_string();

    if out_string == ABORT_COMMAND {
        return Ok(Input::Abort);
    }
    if out_string.is_empty() {
        return Ok(Input::Value(None));
    }

    Ok(Input::Value(Some(out_string)))
}

/// attempts to convert value from [input_string] to [Rating]
///
/// until conversion fails a number of times greater than [MAX_INPUT_ATTEMPTS]
///
/// or [ABORT_COMMAND] is entered
///
/// in which case `Input::Abort` is returned
pub fn input_rating(prompt_str: &str) -> Result<Input<Rating>, Box<dyn Error>> {
    let mut attempt_counter: usize = 0;

    while attempt_counter < MAX_INPUT_ATTEMPTS {
        match input_string(prompt_str)? {
            Input::Abort => return Ok(Input::Abort),
            Input::Value(None) => return Ok(Input::Value(None)),
            Input::Value(Some(input_string)) => match input_string.parse::<f32>() {
                Ok(value) => match Rating::from(value) {
                    Ok(rating) => return Ok(Input::Value(Some(rating))),
                    Err(_) => println!("Input is not a valid rating. Rating must be between 0 and 10."),
                },
                Err(_) => println!("Input is not a valid rating. Rating must be numeric."),
            },
        }

        attempt_counter += 1;
    }

    println!("Failed to provide valid input too many times.");
    Ok(Input::Abort)
}

/// attempts to convert value from [input_string] to `usize` within a given range
///
/// until conversion fails a number of times greater than [MAX_INPUT_ATTEMPTS]
///
/// or [ABORT_COMMAND] is entered
///
/// in which case `Input::Abort` is returned
pub fn input_usize_in_range(prompt_str: &str, range: std::ops::Range<usize>) -> Result<Input<usize>, Box<dyn Error>> {
    let mut attempt_counter: usize = 0;

    while attempt_counter < MAX_INPUT_ATTEMPTS {
        match input_string(prompt_str)? {
            Input::Abort => return Ok(Input::Abort),
            Input::Value(None) => println!("Input is invalid, empty."),
            Input::Value(Some(input_string)) => match input_string.parse::<usize>() {
                Ok(value) => {
                    if range.contains(&value) {
                        return Ok(Input::Value(Some(value)));
                    } else {
                        println!("Input is invalid, not in range.");
                    }
                }
                Err(_) => println!("Input is invalid, must be non negative integer."),
            },
        }

        attempt_counter += 1;
    }

    println!("Failed to provide valid input too many times.");
    Ok(Input::Abort)
}

pub fn print_abort_operation() {
    println!("Aborting Operation");
}
