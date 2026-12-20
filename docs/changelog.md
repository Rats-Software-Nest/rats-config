# Mudanças

## Em desenvolvimento

- Adiciona `AppDirs`, `app_dirs` e `is_valid_app_id` para resolver os diretórios de configuração, cache, estado e dados voláteis de cada aplicação sob `rats/<id>`, rejeitando identificadores fora de `[A-Za-z0-9_-]`.
- Adiciona a documentação Sphinx/MyST com Rustdoc e o workflow `docs.yml`.
- O CI usa cinco jobs e roda em PRs para `develop` e `main`.

[Histórico anterior no repositório](https://github.com/Rats-Software-Nest/rats-config/blob/main/CHANGELOG.md).
