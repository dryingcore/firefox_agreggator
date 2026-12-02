# Workspaces para Firefox

Workspaces numa única janela do Firefox. Cada workspace guarda as próprias abas; um
clique no botão da barra (ou `Ctrl+Alt+1…4`) troca de contexto, e as abas dos outros
workspaces ficam **escondidas, não fechadas** — rolagem, formulários e histórico continuam
onde você deixou. O botão mostra a cor e a inicial do workspace atual; o tema do Firefox
nunca é alterado.

<p align="center">
  <img src="docs/images/light-list.png" width="260" alt="Painel no tema claro" />
  <img src="docs/images/dark-list.png" width="260" alt="Painel no tema escuro" />
  <img src="docs/images/dark-editor.png" width="260" alt="Editor com a paleta de cores" />
</p>

## O que faz

- Vários workspaces numa janela, com nome, ícone e uma cor de uma **paleta de 12 tons**.
- Painel suspenso no botão da barra (`Ctrl+Alt+W`), no estilo dos painéis do Firefox; troca também por atalhos e próximo/anterior (`Ctrl+Alt+PageDown/PageUp`). Os atalhos reais aparecem no rodapé e na dica do botão.
- Não mexe no tema do navegador: funciona com qualquer tema.
- Persistência total: workspaces sobrevivem ao reinício do navegador, mesmo vazios.
- Abas escondidas e ociosas são descarregadas da memória (tempo configurável).
- Mover abas entre workspaces arrastando no painel ou pelo menu de contexto da aba.
- Na primeira execução, importa as janelas abertas como workspaces.
- Abas fixadas ficam visíveis em todos os workspaces (o Firefox não permite escondê-las).

## Arquitetura

Núcleo funcional, casca imperativa:

```
┌──────────────────────────── Background (MV3) ────────────────────────────┐
│  main.ts ─ eventos do browser ─▶ core.wasm (Rust)                         │
│     ▲        (aba criada, ativada,       │  estado + regras               │
│     │         fechada, comando…)         │  devolve Command[]             │
│     └──────── executor.ts ◀──────────────┘  (show/hide/discard/ícone/…)   │
└────────────────────────────────▲─────────────────────────────────────────┘
                                 │ runtime.Port (View ⇄ UiAction)
                    ┌────────────┴────────────┐
                    │ Painel suspenso (React)  │
                    │  shadcn/ui · Tailwind 4  │
                    └─────────────────────────┘
```

- **`crates/core`** — Rust compilado para WebAssembly. Recebe `Envelope { nowMs, event }` e
  devolve uma lista ordenada de `Command`. Não chama o navegador, então toda a lógica
  (troca, reconciliação no início, recuperação de estado corrompido, persistência, descarte)
  é testada com `cargo test`. Os tipos TypeScript são gerados a partir dos tipos Rust
  (`tsify`), então a fronteira Rust ↔ TS é checada pelo compilador.
- **`extension/src/background`** — casca fina em TypeScript: transforma eventos `browser.*`
  em `Event`, executa os `Command` em ordem numa fila serial e reconstrói o estado a cada
  vez que o event page do MV3 acorda.
- **`extension/src/panel`** — popup do botão da barra: React 19 + shadcn/ui (Radix) +
  Tailwind 4 e `dnd-kit`. Só renderiza a `View` e envia `UiAction`.

## Desenvolvimento

Pré-requisitos (versões usadas no build):

| Ferramenta | Versão |
|---|---|
| Rust | 1.96.0 (fixado em `rust-toolchain.toml`, com o target `wasm32-unknown-unknown`) |
| wasm-pack | 0.15.1 (`cargo install wasm-pack --locked`) |
| Node.js | 22 |
| pnpm | 11.28.8 (`packageManager` em `extension/package.json`) |

```bash
./scripts/build.sh                 # testes + build + lint → artifacts/workspaces-<versão>.zip
pnpm -C extension exec web-ext run -s dist --firefox=/caminho/do/firefox
```

Durante o desenvolvimento: `pnpm -C extension dev` recompila a cada mudança; depois de
alterar o Rust, rode de novo o `wasm-pack build` que está em `scripts/build.sh`.

Teste manual antes de publicar: [`docs/manual-test.md`](docs/manual-test.md).

## Build instructions for AMO reviewers

The add-on ships compiled WebAssembly (`assets/workspaces_core_bg-*.wasm`, built from
`crates/core`) and JavaScript bundled by Vite (not minified). To reproduce the package:

1. Install Rust 1.96.0 with the `wasm32-unknown-unknown` target (the toolchain is pinned in
   `rust-toolchain.toml`; `rustup` installs it automatically), wasm-pack 0.15.1
   (`cargo install wasm-pack --version 0.15.1 --locked`), Node.js 22 and pnpm 11.28.8.
2. From the repository root run `./scripts/build.sh`.
3. The package is written to `artifacts/workspaces-<version>.zip`; its contents equal `extension/dist/`.

Notes:

- `web-ext lint` reports two `UNSAFE_VAR_ASSIGNMENT` warnings inside React DOM's
  `dangerouslySetInnerHTML` handler. The add-on never uses `dangerouslySetInnerHTML`.
- The add-on collects no data (`data_collection_permissions: none`) and makes no network requests.
- Permissions: `tabs`/`tabHide` (show and hide tabs per workspace), `sessions` (remember each
  tab's workspace across restarts), `storage` (workspace list and settings), `menus` (tab
  context menu), `alarms` (periodic unloading of idle hidden tabs).
