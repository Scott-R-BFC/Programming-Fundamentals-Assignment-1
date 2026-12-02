//! Game Data Definitions
//!
//! Provides game attribute data and game collection tracker operation data
//!
//! Including Attribute / Operation names, descriptions and associated functions
use crate::game_collection::GameCollection;
use crate::game_collection_tracker_types::*;
use crate::game_collection_tracker_helper_functions::*;
use crate::game_collection_tracker::GameCollectionTracker;

/// contains data describing attributes which can be updated and viewed in the
/// [GameCollectionTracker::menu_loop]
pub const ATTRIBUTES: &[AttributeData] = &[
    AttributeData {
        name: "title",
        input_function: InputFunction::String(input_string),
        update_function: UpdateFunction::String(GameCollection::update_game_title_at_index),
        get_games_function: GetGamesWithAttributeFunction::String(GameCollection::get_games_with_title),
    },
    AttributeData {
        name: "genre",
        input_function: InputFunction::String(input_string),
        update_function: UpdateFunction::String(GameCollection::update_game_genre_at_index),
        get_games_function: GetGamesWithAttributeFunction::String(GameCollection::get_games_with_genre),
    },
    AttributeData {
        name: "publisher",
        input_function: InputFunction::String(input_string),
        update_function: UpdateFunction::String(GameCollection::update_game_publisher_at_index),
        get_games_function: GetGamesWithAttributeFunction::String(GameCollection::get_games_with_publisher),
    },
    AttributeData {
        name: "developer",
        input_function: InputFunction::String(input_string),
        update_function: UpdateFunction::String(GameCollection::update_game_developer_at_index),
        get_games_function: GetGamesWithAttributeFunction::String(GameCollection::get_games_with_developer),
    },
    AttributeData {
        name: "platform",
        input_function: InputFunction::String(input_string),
        update_function: UpdateFunction::String(GameCollection::update_game_platform_at_index),
        get_games_function: GetGamesWithAttributeFunction::String(GameCollection::get_games_with_platform),
    },
    AttributeData {
        name: "personal rating",
        input_function: InputFunction::Rating(input_rating),
        update_function: UpdateFunction::Rating(GameCollection::update_game_personal_rating_at_index),
        get_games_function: GetGamesWithAttributeFunction::Rating(GameCollection::get_games_with_rating_in_range),
    },
];

/// contains data describing operations which can be selected in the [GameCollectionTracker::menu_loop]
pub const OPERATIONS: &[OperationData] = &[
    OperationData {
        shortcut: "q",
        description: "exit program",
        operation: Operation::Exit,
    },
    OperationData {
        shortcut: "vco",
        description: "view collection overview",
        operation: Operation::Immutable(GameCollectionTracker::view_overview),
    },
    OperationData {
        shortcut: "ucn",
        description: "update collection name",
        operation: Operation::Mutable(GameCollectionTracker::update_collection_name),
    },
    OperationData {
        shortcut: "uco",
        description: "update collection owner",
        operation: Operation::Mutable(GameCollectionTracker::update_collection_owner),
    },
    OperationData {
        shortcut: "vag",
        description: "view all games",
        operation: Operation::Immutable(GameCollectionTracker::view_all_games),
    },
    OperationData {
        shortcut: "vga",
        description: "view games with attribute",
        operation: Operation::Immutable(GameCollectionTracker::view_games_with_attribute),
    },
    OperationData {
        shortcut: "add",
        description: "add game",
        operation: Operation::Mutable(GameCollectionTracker::add_game),
    },
    OperationData {
        shortcut: "upd",
        description: "update game",
        operation: Operation::Mutable(GameCollectionTracker::update_game),
    },
    OperationData {
        shortcut: "rem",
        description: "remove game",
        operation: Operation::Mutable(GameCollectionTracker::remove_game),
    },
];
