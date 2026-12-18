# RUSLOG

<p align="center">
  <img src="assets/ruslog-banner.webp" alt="Caranguejo rust-orange do ruslog com indicadores de erro, aviso e sucesso" width="100%">
</p>

Analisador de logs de servidor escrito em Rust. O `ruslog` examina arquivos linha por linha, classifica eventos e permite filtrar por nível, data e texto sem carregar o log inteiro na memória.

## Sumário

- [Visão geral](#visao-geral)
- [Requisitos](#requisitos)
- [Começar rápido](#comecar-rapido)
- [Solução de problemas](#solucao-de-problemas)
- [Como analisar logs](#como-analisar-logs)
- [Filtros](#filtros)
- [Busca de texto](#busca-de-texto)
- [Saída e resumo](#saida-e-resumo)
- [Testes](#testes)
- [Estrutura do projeto](#estrutura-do-projeto)

## Visão geral

O `ruslog` conecta uma CLI ao crate `core` existente. O classificador do `core` identifica `Error`, `Warning` e `Success`; a CLI também trata linhas sem nível reconhecido como informação neutra (`INFO`).

Principais recursos:

- Analisa um ou vários arquivos, ou recebe conteúdo por `stdin`.
- Lê os arquivos em streaming com `BufReader`.
- Filtra por nível, timestamp e texto original.
- Mostra etiquetas coloridas em terminais interativos e respeita `NO_COLOR`.
- Resume as contagens de erros, avisos, sucessos, linhas neutras e total analisado.

## Requisitos

- Rust e Cargo instalados.
- Linux ou macOS para usar o launcher `./ruslog`.

O launcher compila e executa o pacote `ruslog` pelo Cargo. No Windows, execute os comandos equivalentes com `cargo run`.

## Começar rápido

Na raiz do projeto, rode sem argumentos para analisar o log de demonstração incluído:

```bash
./ruslog
```

O arquivo usado nesse exemplo é [`examples/server.log`](examples/server.log). Para ver as opções disponíveis:

```bash
./ruslog --help
./ruslog -h
```

## Como analisar logs

Passe o caminho do arquivo como argumento:

```bash
./ruslog caminho/do/servidor.log
```

Filtre por erros ou avisos:

```bash
./ruslog -f error caminho/do/servidor.log
./ruslog --filter warn caminho/do/servidor.log
```

Passe mais de um arquivo na mesma execução. A CLI prefixa as linhas com o nome do arquivo:

```bash
./ruslog app.log api.log -f error
```

Para ler por `stdin`, use `-`. Um pipe encerra a entrada automaticamente; ao digitar no terminal, pressione `Ctrl+D` no Linux/macOS para indicar o fim da entrada:

```bash
cat servidor.log | ./ruslog -f error -
./ruslog -
```

Também é possível chamar o binário pelo Cargo:

```bash
cargo run -p ruslog -- caminho/do/servidor.log
```

## Solução de problemas

### `Permissão negada` ao executar `./ruslog`

O arquivo não está marcado como executável. Na pasta onde o binário e o log estão salvos, habilite a permissão e passe o log como argumento:

```bash
cd ~/Downloads
chmod +x ./ruslog
./ruslog ./server.log
```

Não é necessário usar `sudo`. Se o arquivo veio dentro de um `.tar.gz`, extraia-o e aplique `chmod +x` ao binário extraído caso a permissão não tenha sido preservada.

### `ruslog: comando não encontrado`

O diretório atual normalmente não faz parte do `PATH`. Execute o arquivo local com `./` e informe o caminho do log:

```bash
./ruslog ./server.log
```

`sudo ./ruslog` não substitui a permissão de execução. Primeiro use `chmod +x ./ruslog`; depois rode sem `sudo`.

## Filtros

Use `-f` ou `--filter`. Os valores não diferenciam maiúsculas de minúsculas. É possível repetir a opção ou separar valores com vírgula.

| Categoria | Aliases |
| --- | --- |
| Erro | `error`, `errors`, `err`, `e`, `fatal`, `crit` |
| Aviso | `warning`, `warnings`, `warn`, `wrn`, `w` |
| Sucesso | `inf`, `i`, `success`, `succ`, `ok`, `s` |
| Informação | `info` |
| Data/hora | `date`, `dates`, `dt`, `time`, `timestamp`, `ts` |

`info` inclui tanto linhas neutras quanto linhas classificadas como sucesso. Os aliases `inf`, `i`, `success`, `succ`, `ok` e `s` selecionam somente sucessos.

Vários filtros de nível são combinados como alternativas. Se combinar data e nível, a linha precisa satisfazer ambos:

```bash
# Erros ou avisos
./ruslog -f error,warn examples/server.log

# Linhas com timestamp que também sejam erros
./ruslog -f date -f error examples/server.log

# Restringe a uma data específica
./ruslog -f date:2026-12-18 examples/server.log
```

O filtro `date` reconhece os formatos ISO `YYYY-MM-DD`, `DD/MM/YYYY`, `YYYY/MM/DD` e syslog `Mmm DD HH:MM:SS`.

Um filtro desconhecido retorna uma mensagem amigável com sugestão de alias próximo.

## Busca de texto

`--search` busca na linha original e ignora maiúsculas/minúsculas por padrão. Combine a busca com filtros:

```bash
./ruslog --search timeout examples/server.log
./ruslog -f error --search database examples/server.log
./ruslog --search Timeout --case-sensitive examples/server.log
```

## Saída e resumo

Cada linha selecionada recebe uma etiqueta alinhada:

- `[ERROR]` para erros.
- `[WARN ]` para avisos.
- `[OK   ]` para sucessos.
- `[INFO ]` para linhas neutras.

As cores aparecem quando a saída é um terminal interativo. Use `--no-color` ou defina `NO_COLOR` para desativá-las. Use `--no-banner` para ocultar o banner.

Ao final, o resumo conta as linhas analisadas por nível, mesmo quando filtros ou busca limitam quais linhas são impressas. Use `--only-summary` para ocultar as linhas e ver somente as contagens:

```bash
./ruslog --only-summary examples/server.log
./ruslog -f error --only-summary examples/server.log
```

Se um arquivo não existir ou não puder ser lido, a CLI informa o problema em `stderr` e termina com código diferente de zero.

## Testes

Execute todos os testes do workspace:

```bash
cargo test --workspace
```

## Estrutura do projeto

```text
core/       Classificação, normalização e regras dos níveis
cli/        Argumentos, filtros, banner e processamento dos arquivos
examples/   Log de servidor de demonstração
assets/     Imagem do banner usada neste README
ruslog      Launcher local: ./ruslog [opções] [arquivo ...]
```# ruslog
