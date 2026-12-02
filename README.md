# BFC_Programming_Fundamentals_Assignment_1

Source code located in `game_collection_tracker/src/` within `.rs` files.

Documentation located in `documentation/game_collection_tracker/index.html`

Design artefacts located in `design_artefacts/`


Whilst working directory is `game_collection_tracker/` or `game_collection_tracker/src/` and `Cargo` installed, 
Automated tests can be executed via `working/directory> cargo test`,
Manual tests can be executed via `cargo test --features manual_test manual -- --nocapture --test-threads=1`

`--features manual_test` runs only tests with the configuration macro `manual_test`

`manual` runs only tests in modules with title containing the substring `manual`

`--` indicates that the following are flags for the resulting binary produced by `cargo test`  

`--nocapture` allows the standard input and output to be shown during tests

`--test-threads=1` ensures only one test runs at a time due to manual testing


Whilst working directory is `game_collection_tracker/` or `game_collection_tracker/src/` and `Cargo` installed, 
Executable can be built via `working/directory> cargo build` with an optional flag `--release`,
Resulting executable will be found in `game_collection_tracker/target/debug/game_collection_tracker.exe` or equivalent file ending for the OS,
If used `--release` flag, executable will be in `.../target/release/...`
