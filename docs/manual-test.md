# Roteiro de teste manual

Rodar no Firefox Developer Edition (ou outro Firefox ≥ 140) com
`pnpm -C extension exec web-ext run -s dist --firefox=/opt/firefox-developer/firefox`
(ou instalando `artifacts/*.zip` em `about:debugging` → "Carregar extensão temporária").

Marque cada item:

- [ ] Com 3 janelas abertas, instalar → o painel abre com o aviso de primeira execução → "Importar as outras janelas" → 4 workspaces, tudo numa janela.
- [ ] Trocar pelo painel, por `Ctrl+Alt+1…4` e por `Ctrl+Alt+PageDown/PageUp`; tema e ícone da barra mudam junto.
- [ ] Preencher um formulário no workspace A, ir para B e voltar → texto e rolagem preservados.
- [ ] Fechar e abrir o Firefox → workspaces, cores, abas e workspace ativo voltam; um workspace vazio continua na lista.
- [ ] Fechar a última aba de um workspace → continua nele, com uma aba nova.
- [ ] Aba fixada aparece em todos os workspaces.
- [ ] Menu de contexto da aba → "Mover para workspace" → a aba some e aparece no destino.
- [ ] Arrastar uma aba do painel sobre outro workspace → move; arrastar um workspace → reordena.
- [ ] Arrastar uma aba para fora da janela → a nova janela fica no workspace da aba.
- [ ] Criar, editar (nome, ícone, cor pelo seletor e pelos campos HEX/RGB) e excluir workspace; excluir o único workspace fica bloqueado.
- [ ] Desligar "Tingir o navegador" → tema original volta; religar → tingimento volta.
- [ ] Configurar descarte em 5 min, esperar → abas escondidas aparecem esmaecidas no painel (descarregadas) e recarregam ao voltar.
- [ ] Recarregar a extensão em `about:debugging` → nenhuma aba muda de workspace.
- [ ] Tema claro e escuro do sistema → painel acompanha.
- [ ] Abas dentro de um grupo de abas nativo do Firefox: trocar de workspace e voltar; anotar no README qualquer limitação observada.
