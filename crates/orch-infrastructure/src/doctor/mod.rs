//! Doctor outbound adapters.

pub mod fs_config_disk_usage;
pub mod os_environment_probe;

pub use fs_config_disk_usage::FsConfigDiskUsage;
pub use os_environment_probe::OsEnvironmentProbe;
