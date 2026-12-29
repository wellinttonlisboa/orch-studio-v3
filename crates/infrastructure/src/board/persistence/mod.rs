//! Board persistence adapters.

mod board_file_schema;
mod board_lock;
mod file_board_repository;
mod labels_of_types;

pub use file_board_repository::FileBoardRepository;
