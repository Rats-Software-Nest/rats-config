# Uso

Inclua `rats-config` no manifesto do consumidor. No checkout integrado, mantenha
os crates rats lado a lado e siga as revisões registradas no seu projeto.
Use uma revisão publicada na `main` ao preparar uma versão estável.

Use `app_dirs` com um identificador ASCII de aplicação. `AppDirs` separa configuração, cache, estado e dados voláteis. `load` aplica padrões, configurações globais e configurações locais. `save` substitui o TOML por gravação atômica.
