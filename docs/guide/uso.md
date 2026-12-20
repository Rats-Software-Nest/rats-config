# Uso

Inclua `rats-config` no manifesto do consumidor. No checkout integrado, mantenha
os crates rats lado a lado e siga as revisões registradas no seu projeto.
Use uma revisão publicada na `main` ao preparar uma versão estável.

## Diretórios da aplicação

`app_dirs(id)` resolve os diretórios de uma aplicação sob `rats/<id>`. O
identificador aceita letras ASCII, dígitos, hífen e sublinhado; qualquer outro
valor, inclusive `.` e `..`, retorna `None`. Confira um identificador antes do
uso com `is_valid_app_id`.

| Campo | Linux (XDG) | Uso |
| --- | --- | --- |
| `config` | `$XDG_CONFIG_HOME/rats/<id>` (`~/.config`) | Configuração editável |
| `cache` | `$XDG_CACHE_HOME/rats/<id>` (`~/.cache`) | Cache descartável |
| `state` | `$XDG_STATE_HOME/rats/<id>` (`~/.local/state`) | Histórico, sessões e estado persistente |
| `runtime` | `$XDG_RUNTIME_DIR/rats/<id>` ou `None` | Dados voláteis da sessão |

No macOS e no Windows valem os diretórios equivalentes do crate `directories`;
`state` usa o diretório de dados locais quando o sistema não define um diretório
de estado. A biblioteca não cria diretórios nem ajusta permissões: a aplicação
decide quando criá-los e como proteger dados sensíveis.

```rust
let Some(dirs) = rats_config::app_dirs("rats-chatgpt") else {
    return; // identificador inválido ou diretório pessoal indisponível
};
let global = rats_config::config_dir().unwrap_or_default().join("config.toml");
let config: toml::Table =
    rats_config::load(toml::Table::new(), &global, &dirs.config.join("config.toml"))?;
```

## Configuração em camadas

`load` aplica padrões, configurações globais e configurações locais. `save` substitui o TOML por gravação atômica.
