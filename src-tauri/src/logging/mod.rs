use log::LevelFilter;
use simplelog::{Config, WriteLogger};
use std::fs::{self, File};
use std::path::Path;

pub fn init(app_data_dir: &Path) -> Result<(), String> {
    let log_dir = app_data_dir.join("logs");
    fs::create_dir_all(&log_dir).map_err(|error| format!("Не удалось создать каталог логов: {error}"))?;
    let log_file = File::options()
        .create(true)
        .append(true)
        .open(log_dir.join("spotwin.log"))
        .map_err(|error| format!("Не удалось открыть лог-файл: {error}"))?;
    WriteLogger::init(LevelFilter::Info, Config::default(), log_file)
        .map_err(|error| format!("Не удалось инициализировать логгер: {error}"))?;
    Ok(())
}
