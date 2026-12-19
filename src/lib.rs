//! Configuração TOML em camadas e persistência por substituição atômica.

use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
};
use toml::Table;

/// Resolve o diretório de configuração do ecossistema, quando disponível.
pub fn config_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.config_dir().join("rats"))
}

/// Diretórios da aplicação. O identificador aceita letras ASCII, dígitos, hífen e sublinhado.
#[derive(Debug, Clone)]
pub struct AppDirs {
    pub config: PathBuf,
    pub cache: PathBuf,
    pub state: PathBuf,
    pub runtime: Option<PathBuf>,
}

pub fn app_dirs(id: &str) -> Option<AppDirs> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return None;
    }
    let base = directories::BaseDirs::new()?;
    let scoped = |p: &Path| p.join("rats").join(id);
    Some(AppDirs {
        config: scoped(base.config_dir()),
        cache: scoped(base.cache_dir()),
        state: scoped(base.state_dir().unwrap_or_else(|| base.data_local_dir())),
        runtime: base.runtime_dir().map(scoped),
    })
}

fn read(path: &Path) -> io::Result<Table> {
    match fs::read_to_string(path) {
        Ok(text) => toml::from_str(&text).map_err(|err| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {err}", path.display()),
            )
        }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Table::new()),
        Err(err) => Err(err),
    }
}

fn merge(base: &mut Table, overlay: Table) {
    for (key, value) in overlay {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(target)), toml::Value::Table(source)) => merge(target, source),
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

/// Carrega padrões, arquivo global e arquivo da aplicação em ordem crescente de prioridade.
pub fn load<T: DeserializeOwned>(
    mut defaults: Table,
    global: &Path,
    application: &Path,
) -> io::Result<T> {
    merge(&mut defaults, read(global)?);
    merge(&mut defaults, read(application)?);
    defaults
        .try_into()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))
}

/// Salva TOML em um temporário ao lado do destino e substitui o arquivo em uma operação.
pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    let data = toml::to_string_pretty(value)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(data.as_bytes())?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|err| err.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_tables_and_preserves_previous_content_on_invalid_input() {
        let folder = tempfile::tempdir().unwrap();
        let global = folder.path().join("global.toml");
        let app = folder.path().join("app.toml");
        fs::write(&global, "[ui]\nsize = 12\nmouse = true").unwrap();
        fs::write(&app, "[ui]\nsize = 18").unwrap();
        let result: Table = load(Table::new(), &global, &app).unwrap();
        assert_eq!(result["ui"]["size"].as_integer(), Some(18));
        assert_eq!(result["ui"]["mouse"].as_bool(), Some(true));
        save(&app, &result).unwrap();
        assert_eq!(read(&app).unwrap(), result);
        fs::write(&app, "[broken").unwrap();
        assert_eq!(
            load::<Table>(Table::new(), &global, &app)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
    }
}
