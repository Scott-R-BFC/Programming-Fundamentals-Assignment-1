//! Game Collection Tracker Type Definitions
//! 
//! provides types used in GameCollectionTracker methods and in game_data definitions
use std::error::Error;

use crate::rating::Rating;
use crate::game::Game;
use crate::game_collection::GameCollection;
use crate::game_collection_tracker::GameCollectionTracker;


/// result of input function which can provide some value, no value or cause the calling function to
/// abort operation
pub enum Input<T> {
    Value(Option<T>),
    Abort,
}

type InputFunctionSignature<T> = fn(&str) -> Result<Input<T>, Box<dyn Error>>;
/// types of function which provide an input associated with a [Game] attribute
pub enum InputFunction {
    String(InputFunctionSignature<String>),
    Rating(InputFunctionSignature<Rating>),
}

type UpdateFunctionSignature<T> = fn(&mut GameCollection, usize, Option<T>) -> Result<(), Box<dyn Error>>;
/// types of [GameCollection] method which update a [Game]'s attribute at a given index in the
/// collection
pub enum UpdateFunction {
    String(UpdateFunctionSignature<String>),
    Rating(UpdateFunctionSignature<Rating>),
}

/// types of [GameCollection] method which get all games in the collection associated with a given
/// attribute
pub enum GetGamesWithAttributeFunction {
    String(for<'a> fn(&'a GameCollection, &str) -> Option<Vec<&'a Game>>),
    Rating(for<'a> fn(&'a GameCollection, std::ops::Range<Rating>) -> Option<Vec<&'a Game>>),
}

/// contains data describing a [Game] attribute and its associated functions for inputting, updating
/// and retrieving [Game]s with that matching attribute from a collection
pub struct AttributeData {
    pub name: &'static str,
    pub input_function: InputFunction,
    pub update_function: UpdateFunction,
    pub get_games_function: GetGamesWithAttributeFunction,
}

/// types of method to be called on the GameCollectionTracker in the [GameCollectionTracker::menu_loop]
pub enum Operation {
    Exit,
    Immutable(fn(&GameCollectionTracker) -> Result<(), Box<dyn Error>>),
    Mutable(fn(&mut GameCollectionTracker) -> Result<(), Box<dyn Error>>),
}

/// contains data describing an operation which can be selected in the [GameCollectionTracker::menu_loop]
pub struct OperationData {
    pub shortcut: &'static str,
    pub description: &'static str,
    pub operation: Operation,
}

