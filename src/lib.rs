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

/// Diretórios de uma aplicação rats, todos sob o subdiretório `rats/<id>`.
///
/// No Linux, os caminhos seguem a especificação XDG Base Directory, por exemplo
/// `~/.config/rats/<id>`, `~/.cache/rats/<id>` e `~/.local/state/rats/<id>`.
/// A biblioteca só resolve os caminhos: criar os diretórios e definir permissões
/// fica a cargo da aplicação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    /// Configuração editável pelo usuário.
    pub config: PathBuf,
    /// Cache descartável.
    pub cache: PathBuf,
    /// Estado persistente da aplicação, como histórico e sessões. Usa o diretório
    /// de dados locais quando o sistema não define um diretório de estado.
    pub state: PathBuf,
    /// Dados voláteis da sessão, como sockets. `None` quando o sistema não os define.
    pub runtime: Option<PathBuf>,
}

/// Diretórios base do sistema, separados da resolução para permitir testes.
struct Roots<'a> {
    config: &'a Path,
    cache: &'a Path,
    state: Option<&'a Path>,
    data_local: &'a Path,
    runtime: Option<&'a Path>,
}

/// Indica se `id` pode nomear o subdiretório de uma aplicação.
///
/// Aceita apenas letras ASCII, dígitos, hífen e sublinhado, o que exclui
/// separadores de caminho, `.` e `..`.
pub fn is_valid_app_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn resolve(id: &str, roots: Roots<'_>) -> Option<AppDirs> {
    if !is_valid_app_id(id) {
        return None;
    }
    let scoped = |p: &Path| p.join("rats").join(id);
    Some(AppDirs {
        config: scoped(roots.config),
        cache: scoped(roots.cache),
        state: scoped(roots.state.unwrap_or(roots.data_local)),
        runtime: roots.runtime.map(scoped),
    })
}

/// Resolve os diretórios da aplicação `id`.
///
/// Retorna `None` quando `id` é inválido (veja [`is_valid_app_id`]) ou quando o
/// sistema não informa o diretório pessoal do usuário.
pub fn app_dirs(id: &str) -> Option<AppDirs> {
    if !is_valid_app_id(id) {
        return None;
    }
    let base = directories::BaseDirs::new()?;
    resolve(
        id,
        Roots {
            config: base.config_dir(),
            cache: base.cache_dir(),
            state: base.state_dir(),
            data_local: base.data_local_dir(),
            runtime: base.runtime_dir(),
        },
    )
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

    fn roots<'a>(state: Option<&'a Path>, runtime: Option<&'a Path>) -> Roots<'a> {
        Roots {
            config: Path::new("/h/.config"),
            cache: Path::new("/h/.cache"),
            state,
            data_local: Path::new("/h/.local/share"),
            runtime,
        }
    }

    #[test]
    fn resolves_app_dirs_under_rats_namespace() {
        let dirs = resolve(
            "rats-chatgpt",
            roots(
                Some(Path::new("/h/.local/state")),
                Some(Path::new("/run/user/1000")),
            ),
        )
        .unwrap();
        assert_eq!(dirs.config, Path::new("/h/.config/rats/rats-chatgpt"));
        assert_eq!(dirs.cache, Path::new("/h/.cache/rats/rats-chatgpt"));
        assert_eq!(dirs.state, Path::new("/h/.local/state/rats/rats-chatgpt"));
        assert_eq!(
            dirs.runtime.as_deref(),
            Some(Path::new("/run/user/1000/rats/rats-chatgpt"))
        );
    }

    #[test]
    fn state_falls_back_to_local_data_and_runtime_is_optional() {
        let dirs = resolve("rtm_2", roots(None, None)).unwrap();
        assert_eq!(dirs.state, Path::new("/h/.local/share/rats/rtm_2"));
        assert_eq!(dirs.runtime, None);
    }

    #[test]
    fn rejects_invalid_identifiers() {
        for id in [
            "",
            ".",
            "..",
            "../secret",
            "a/b",
            "a\\b",
            "/abs",
            "C:",
            "com espaço",
            "ação",
            "a.b",
        ] {
            assert!(!is_valid_app_id(id), "{id:?}");
            assert!(resolve(id, roots(None, None)).is_none(), "{id:?}");
            assert!(app_dirs(id).is_none(), "{id:?}");
        }
        assert!(is_valid_app_id("rats-chatgpt_2"));
    }

    #[test]
    fn app_dirs_uses_system_directories() {
        let Some(base) = directories::BaseDirs::new() else {
            assert!(app_dirs("rats-config").is_none());
            return;
        };
        let dirs = app_dirs("rats-config").unwrap();
        assert_eq!(
            dirs.config,
            base.config_dir().join("rats").join("rats-config")
        );
        assert_eq!(
            dirs.cache,
            base.cache_dir().join("rats").join("rats-config")
        );
        assert!(dirs.state.ends_with(Path::new("rats").join("rats-config")));
    }
}
