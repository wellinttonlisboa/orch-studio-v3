//! Board persistence adapters.

mod board_file_schema;
mod board_lock;
mod file_board_repository;

pub use file_board_repository::FileBoardRepository;
