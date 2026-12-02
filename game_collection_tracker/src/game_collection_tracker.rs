//! Game Collection Tracker Object Definition
//!
//! Contains Game Collection
//!
//! Implements add game, view game(s), search game(s), update game, remove game methods
//!
//! Implements menu loop method

use crate::game::Game;
use crate::game_data::*;

use crate::game_collection::GameCollection;
use crate::rating::Rating;
use crate::game_collection_tracker_constants::*;
use crate::game_collection_tracker_types::*;
use crate::game_collection_tracker_helper_functions::*;

use std::error::Error;


/// contains a [GameCollection]
pub struct GameCollectionTracker {
    game_collection: GameCollection,
}

/// provides methods for the following:
/// - constructing new GameCollectionTracker
/// - selecting data for `Operations` selected in [GameCollectionTracker::menu_loop]
impl GameCollectionTracker {
    // constructor
    pub fn new() -> GameCollectionTracker {
        GameCollectionTracker {
            game_collection: GameCollection::new(),
        }
    }

    /// prompts user to select a [Game] attribute until either
    /// - successfully selected [Game] attribute
    /// - unsucessfully selected [Game] attribute a number of times greater than [MAX_INPUT_ATTEMPTS]
    /// - a `std::io` error occurs when inputting the attribute to be selected
    fn input_select_attribute(game: Option<(&GameCollection, usize)>) -> Result<Option<String>, Box<dyn Error>> {
        let mut select_attribute_prompt_count: usize = 0;

        loop {
            println!("Select Attribute:\n");
            println!("To select all attributes, enter \"{}\".", ALL_COMMAND);
            println!("To abort, enter \"{}\".", ABORT_COMMAND);
            println!("Attribute...");
            println!("Number\tName\t\t:\tValue");

            match game {
                Some((collection, game_index)) => collection.print_game_at_index(game_index),
                None => Game::print_empty(),
            }

            match input_string("Enter Attribute Number or Attribute Name: ")? {
                Input::Value(option) => match option {
                    Some(v) => return Ok(Some(v)),
                    None => {
                        select_attribute_prompt_count += 1;
                        if select_attribute_prompt_count > MAX_INPUT_ATTEMPTS {
                            println!("Failed to provide valid input too many times.");
                            return Ok(None);
                        }
                    }
                },
                Input::Abort => {
                    return Ok(None);
                }
            }
        }
    }


    // input collection data
    /// prompts user to select an index associated with a [Game] until either
    /// - successfully selected index
    /// - unsucessfully selected index a number of times greater than [MAX_INPUT_ATTEMPTS]
    /// - a `std::io` error occurs when inputting the index to be selected
    fn input_select_game_index(&self) -> Result<Option<usize>, Box<dyn Error>> {
        let mut select_game_prompt_count = 0;

        let n_games = self.game_collection.len();
        if n_games == 0 {
            println!("Cannot Select Game. No Games.");
            return Ok(None);
        }

        loop {
            println!("Select Game.");
            println!("To abort, enter \"{}\".", ABORT_COMMAND);
            self.game_collection.print_games();

            match input_usize_in_range(format!("Enter Game Collection Number (in the inclusive range {} .. {}): ", 0, n_games - 1).as_str(), 0..n_games)? {
                Input::Abort => {
                    return Ok(None);
                }
                Input::Value(Some(value)) => return Ok(Some(value)),
                Input::Value(None) => {
                    select_game_prompt_count += 1;
                    if select_game_prompt_count > MAX_INPUT_ATTEMPTS {
                        println!("Failed to provide valid input too many times");
                        return Ok(None);
                    }
                }
            }
        }
    }


    // update collection data
    /// prompts user to enter a value for each of the [Game] attributes to be added to the
    ///
    /// [GameCollection] until either
    /// - all attribute values successfully entered
    /// - the [ABORT_COMMAND] is entered
    /// - a `std::io` error occurs when inputting an attribute value
    pub fn add_game(&mut self) -> Result<(), Box<dyn Error>> {
        println!();
        println!("Entering game details:");
        println!("To abort, enter \"{}\".", ABORT_COMMAND);

        let title: Option<String> = match input_string("Enter Game Title: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };
        let genre: Option<String> = match input_string("Enter Game Genre: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };
        let publisher: Option<String> = match input_string("Enter Game Publisher: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };
        let developer: Option<String> = match input_string("Enter Game Developer: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };
        let platform: Option<String> = match input_string("Enter Game Platform: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };

        let personal_rating: Option<Rating> = match input_rating("Enter Game Personal Rating: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };

        self.game_collection
            .add_game(Game::new(title, genre, publisher, developer, platform, personal_rating));

        Ok(())
    }

    /// prompts user to select a [Game] in the [GameCollection]
    ///
    /// then prompts user to select a [Game] attribute
    ///
    /// then prompts user to input a new value for the selected attribute
    ///
    /// then updates the selected attribute
    pub fn update_game(&mut self) -> Result<(), Box<dyn Error>> {
        println!();
        println!("Updating Game Attribute");
        let game_index: usize = match self.input_select_game_index()? {
            Some(v) => v,
            None => {
                println!("Game update aborted.");
                return Ok(());
            }
        };

        let input: String = match GameCollectionTracker::input_select_attribute(Some((&self.game_collection, game_index)))? {
            Some(v) => v.to_lowercase(),
            None => {
                print_abort_operation();
                return Ok(());
            }
        };

        println!("To abort, enter \"{}\".", ABORT_COMMAND);
        let update_all_attributes = input == ALL_COMMAND;

        for (i, attribute) in ATTRIBUTES.iter().enumerate() {
            if !update_all_attributes && input != i.to_string() && input != attribute.name {
                continue;
            }

            match attribute.update_function {
                UpdateFunction::String(update_function) => update_function(
                    &mut self.game_collection,
                    game_index,
                    match attribute.input_function {
                        InputFunction::String(input_function) => match input_function(format!("Enter updated {}: ", attribute.name).as_str())? {
                            Input::Value(v) => v,
                            Input::Abort => {
                                print_abort_operation();
                                return Ok(());
                            }
                        },
                        _ => {
                            print_abort_operation();
                            return Err("Only InputFunction::String should be called to update string attribute".into());
                        }
                    },
                )?,
                UpdateFunction::Rating(update_function) => update_function(
                    &mut self.game_collection,
                    game_index,
                    match attribute.input_function {
                        InputFunction::Rating(input_function) => match input_function(format!("Enter updated {}: ", attribute.name).as_str())? {
                            Input::Value(v) => v,
                            Input::Abort => {
                                print_abort_operation();
                                return Ok(());
                            }
                        },
                        _ => {
                            print_abort_operation();
                            return Err("Only InputFunction::Rating should be called to update rating attribute".into());
                        }
                    },
                )?,
            }
        }

        Ok(())
    }

    /// prompts user to select a [Game] in the [GameCollection]
    /// then removes the game from the collection if it exists
    pub fn remove_game(&mut self) -> Result<(), Box<dyn Error>> {
        println!();
        println!("Removing Game");
        let game_index: usize = match self.input_select_game_index()? {
            Some(v) => v,
            None => {
                print_abort_operation();
                return Ok(());
            }
        };

        self.game_collection.remove_game_at_index(game_index)?;

        Ok(())
    }

    /// prompts user to input a new name for the [GameCollection]
    pub fn update_collection_name(&mut self) -> Result<(), Box<dyn Error>> {
        self.view_overview()?;

        println!();

        let input: Option<String> = match input_string("Enter new collection name: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };

        self.game_collection.set_name(input);

        Ok(())
    }

    /// prompts user to input a new owner for the [GameCollection]
    pub fn update_collection_owner(&mut self) -> Result<(), Box<dyn Error>> {
        self.view_overview()?;

        println!();

        let input: Option<String> = match input_string("Enter new collection owner: ")? {
            Input::Value(v) => v,
            Input::Abort => {
                print_abort_operation();
                return Ok(());
            }
        };

        self.game_collection.set_owner(input);

        Ok(())
    }

    // io loop
    /// prompts user to select an [Operation] to be performed
    ///
    /// informs the user if their input doesn't select an [Operation]
    ///
    /// leads to the end of the program if `Operation::Exit` is selected
    ///
    /// otherwise performs the Operation
    pub fn menu_loop(&mut self) -> Result<(), Box<dyn Error>> {
        'main: loop {
            println!();
            clear_console();

            self.print_menu();
            println!("Select Operation.");

            let input: String = match input_string("Enter Operation Number, Shortcut or Description: ")? {
                Input::Value(Some(v)) => v.to_lowercase(),
                _ => String::new(),
            };

            let mut valid_input: bool = false;

            for (i, operation_data) in OPERATIONS.iter().enumerate() {
                if input != i.to_string() && input != operation_data.shortcut && input != operation_data.description {
                    continue;
                }

                valid_input = true;

                match operation_data.operation {
                    Operation::Exit => break 'main,
                    Operation::Immutable(op) => op(self)?,
                    Operation::Mutable(op) => op(self)?,
                }
            }

            if !valid_input {
                println!("Invalid Operation Selection");
            }

            await_return()?;
        }

        Ok(())
    }

    // output
    /// outputs the number, shortcut and description of each [Operation]
    fn print_menu(&self) {
        println!("Game Collection Tracker Menu");
        println!("-------------------------------------");
        println!("Operation...");
        println!("Number.\tShortcut\tDescription");
        for (i, operation_data) in OPERATIONS.iter().enumerate() {
            println!("{}.\t{}\t{}", i, operation_data.shortcut, operation_data.description);
        }
    }

    /// outputs the [GameCollection] overvieew
    pub fn view_overview(&self) -> Result<(), Box<dyn Error>> {
        println!();
        self.game_collection.print_overview();

        Ok(())
    }

    /// outputs each [Game] in the [GameCollection]
    pub fn view_all_games(&self) -> Result<(), Box<dyn Error>> {
        println!();
        self.game_collection.print_games();

        Ok(())
    }

    /// prompts user to select an attribute
    ///
    /// then prompts user to input an attribute value(s) to select [Game]'s who's attributes match the
    /// inputted value(s)
    ///
    /// outputs each [Game] in the [GameCollection] where the [Game] has attributes matching the
    /// user's selection
    pub fn view_games_with_attribute(&self) -> Result<(), Box<dyn Error>> {
        println!("Viewing Games with Selected Attribute");

        let input: String = match GameCollectionTracker::input_select_attribute(None)? {
            Some(v) => v.to_lowercase(),
            None => {
                print_abort_operation();
                return Ok(());
            }
        };

        let mut valid_games: Vec<&Game> = Vec::new();

        if input == ALL_COMMAND {
            self.view_all_games()?;
            return Ok(());
        }

        for (i, attribute) in ATTRIBUTES.iter().enumerate() {
            if input != i.to_string() && input != attribute.name {
                continue;
            }

            let games_with_attribute: Option<Vec<&Game>> = match attribute.get_games_function {
                GetGamesWithAttributeFunction::String(get_games) => {
                    let value = match input_string("Enter Attribute Value: ")? {
                       Input::Value(Some(v)) => v,
                        _ => {
                            print_abort_operation();
                            return Ok(());
                        }
                    };

                    get_games(&self.game_collection, &value)
                }
                GetGamesWithAttributeFunction::Rating(get_games) => {
                    let lower_bound = match input_rating("Enter Rating Lower Bound: ")? {
                        Input::Value(Some(v)) => v,
                        _ => {
                            print_abort_operation();
                            return Ok(());
                        }
                    };

                    let upper_bound = match input_rating("Enter Rating Upper Bound: ")? {
                        Input::Value(Some(v)) => v,
                        _ => {
                            print_abort_operation();
                            return Ok(());
                        }
                    };

                    get_games(&self.game_collection, lower_bound..upper_bound)
                }
            };

            match games_with_attribute {
                Some(games) => valid_games.extend(games),
                None => {
                    println!("No Games with Matching Attribute");
                }
            }
        }

        GameCollection::print_game_slice(&valid_games);

        println!("{}", input);
        Ok(())
    }
}
