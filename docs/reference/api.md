# Referência Rust

<a href="../rustdoc/rats_config/index.html">Abrir Rustdoc</a>.

- `app_dirs(id) -> Option<AppDirs>`: diretórios `config`, `cache`, `state` e `runtime` da aplicação sob `rats/<id>`.
- `is_valid_app_id(id) -> bool`: valida o identificador aceito por `app_dirs`.
- `config_dir() -> Option<PathBuf>`: diretório de configuração global do ecossistema.
- `load` e `save`: configuração TOML em camadas e gravação atômica.

Detalhes e exemplos em [Uso](../guide/uso.md).
