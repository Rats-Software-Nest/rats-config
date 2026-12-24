# rats-config

Diretórios por sistema operacional para o ecossistema e para cada aplicação (`app_dirs`), mesclagem recursiva de tabelas, desserialização tipada e gravação por substituição atômica. Migração de esquemas pertence à aplicação até existir um contrato comum.

## Desenvolvimento

Requer Rust 1.92 ou posterior. Em um checkout integrado, mantenha os repositórios irmãos no mesmo diretório.

```sh
cargo test --locked --jobs 5
cargo doc --locked --no-deps --jobs 5
```
