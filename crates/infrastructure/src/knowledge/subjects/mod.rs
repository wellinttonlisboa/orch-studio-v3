//! Models that read the subject of a text.

mod cli_words;
mod local_model;
mod model_files;
mod services;
mod subject_models;
mod tensor_file;
mod text_encoder;

pub use cli_words::CliWordFinder;
pub use local_model::LocalSubjectModel;
pub use services::ServiceSubjectModel;
pub use subject_models::SubjectModels;
